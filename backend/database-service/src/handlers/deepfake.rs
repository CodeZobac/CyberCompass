use std::collections::HashSet;

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;
use serde_json::Value;
use sqlx::{PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

use crate::{
    db::Db,
    middleware::Auth,
    models::deepfake::{
        DeepfakeAttemptContext, DeepfakeChallengeItem, DeepfakeChallengeSet,
        DeepfakeIndicatorPrompt, DeepfakeMediaDto, DeepfakeOptionDto, DeepfakeVerdictResponse,
        IndicatorBreakdown, IndicatorResult, SubmitDeepfakeVerdict,
    },
    ServerError,
};

#[derive(Debug, Deserialize)]
pub struct DeepfakeQuery {
    pub locale: Option<String>,
}

fn locale(value: Option<&str>) -> &'static str {
    if value == Some("pt") {
        "pt"
    } else {
        "en"
    }
}

fn weighted_confidence(rows: &[(bool, i32)]) -> i16 {
    if rows.is_empty() {
        return 0;
    }
    let (correct, total) =
        rows.iter()
            .fold((0.0, 0.0), |(correct, total), (is_correct, difficulty)| {
                let weight = 1.0 + 0.25 * (*difficulty as f64 - 1.0);
                (
                    correct + if *is_correct { weight } else { 0.0 },
                    total + weight,
                )
            });
    (100.0 * correct / total).round().clamp(0.0, 100.0) as i16
}

fn recommended_difficulty(rows: &[(bool, i32)], confidence: i16) -> i32 {
    let current = rows.first().map(|row| row.1).unwrap_or(1);
    let last_two_correct = rows.len() >= 2 && rows[0].0 && rows[1].0;
    let last_two_wrong = rows.len() >= 2 && !rows[0].0 && !rows[1].0;
    if confidence >= 80 && last_two_correct {
        (current + 1).min(5)
    } else if confidence < 50 || last_two_wrong {
        (current - 1).max(1)
    } else {
        current.clamp(1, 5)
    }
}

async fn recent_attempts<'e, E>(executor: E, user_id: &str) -> Result<Vec<(bool, i32)>, ServerError>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    sqlx::query(
        r#"SELECT attempt.is_correct, challenge.difficulty
           FROM deepfake_attempts attempt
           JOIN challenges challenge ON challenge.id = attempt.challenge_id
           WHERE attempt.user_id = $1
           ORDER BY attempt.created_at DESC, attempt.id DESC
           LIMIT 20"#,
    )
    .bind(user_id)
    .map(|row: sqlx::postgres::PgRow| (row.get("is_correct"), row.get("difficulty")))
    .fetch_all(executor)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))
}

async fn total_attempts(db: &PgPool, user_id: &str) -> Result<i64, ServerError> {
    sqlx::query_scalar("SELECT COUNT(*) FROM deepfake_attempts WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(db)
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))
}

#[utoipa::path(
    get,
    path = "/api/v1/challenges",
    params(("category" = String, Query), ("locale" = Option<String>, Query)),
    responses((status = 200, description = "Deepfake challenge set", body = DeepfakeChallengeSet)),
    security(("bearer_auth" = [])),
    tag = "challenges"
)]
pub async fn get_deepfake_challenges(
    auth: Auth,
    State(db): State<Db>,
    Query(query): Query<DeepfakeQuery>,
) -> Result<Json<Value>, ServerError> {
    let selected_locale = locale(query.locale.as_deref());
    let challenge_rows = sqlx::query(
        r#"SELECT challenge.id, COALESCE(i18n.title, challenge.title) AS title,
                  COALESCE(i18n.description, challenge.description) AS description,
                  challenge.difficulty, challenge.order_index,
                  media.media_kind, media.asset_path, asset.id AS asset_id,
                  COALESCE(asset.mime_type, media.mime_type) AS mime_type,
                  COALESCE(asset.duration_ms, media.duration_ms) AS duration_ms,
                  media.time_limit_seconds,
                  COALESCE(variant.transcript, media_i18n.transcript) AS transcript,
                  media_i18n.captions_path
           FROM challenges challenge
           JOIN challenge_categories category ON category.id = challenge.category_id
           JOIN deepfake_media media ON media.challenge_id = challenge.id
           LEFT JOIN challenges_i18n i18n
             ON i18n.challenge_id = challenge.id AND i18n.locale = $1
           LEFT JOIN deepfake_media_i18n media_i18n
             ON media_i18n.challenge_id = challenge.id AND media_i18n.locale = $1
           LEFT JOIN deepfake_media_variants variant
             ON variant.challenge_id = challenge.id AND variant.locale = $1
           LEFT JOIN deepfake_media_assets asset
             ON asset.id = variant.asset_id AND asset.status = 'ready'
           WHERE category.slug = 'deepfakes' AND challenge.is_published = true
             AND (asset.id IS NOT NULL OR media.asset_path IS NOT NULL)
           ORDER BY challenge.order_index"#,
    )
    .bind(selected_locale)
    .fetch_all(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;

    let mut challenges = Vec::with_capacity(challenge_rows.len());
    for row in challenge_rows {
        let challenge_id: Uuid = row.get("id");
        let options = sqlx::query(
            r#"SELECT option.id, COALESCE(i18n.content, option.content) AS label
               FROM challenge_options option
               LEFT JOIN challenge_options_i18n i18n
                 ON i18n.option_id = option.id AND i18n.locale = $2
               WHERE option.challenge_id = $1
               ORDER BY option.content DESC"#,
        )
        .bind(challenge_id)
        .bind(selected_locale)
        .map(|option: sqlx::postgres::PgRow| DeepfakeOptionDto {
            id: option.get("id"),
            label: option.get("label"),
        })
        .fetch_all(&db)
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;

        let indicators = sqlx::query(
            r#"SELECT indicator.id, i18n.label, i18n.tooltip
               FROM deepfake_indicators indicator
               JOIN deepfake_indicators_i18n i18n
                 ON i18n.indicator_id = indicator.id AND i18n.locale = $2
               WHERE indicator.challenge_id = $1
               ORDER BY indicator.order_index"#,
        )
        .bind(challenge_id)
        .bind(selected_locale)
        .map(|indicator: sqlx::postgres::PgRow| DeepfakeIndicatorPrompt {
            id: indicator.get("id"),
            label: indicator.get("label"),
            tooltip: indicator.get("tooltip"),
        })
        .fetch_all(&db)
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;

        challenges.push(DeepfakeChallengeItem {
            id: challenge_id,
            title: row.get("title"),
            description: row.get("description"),
            difficulty: row.get("difficulty"),
            order_index: row.get("order_index"),
            media: DeepfakeMediaDto {
                kind: row.get("media_kind"),
                url: row
                    .get::<Option<Uuid>, _>("asset_id")
                    .map(|id| format!("/api/deepfakes/media/{id}"))
                    .unwrap_or_else(|| {
                        row.get::<Option<String>, _>("asset_path")
                            .unwrap_or_default()
                    }),
                mime_type: row.get("mime_type"),
                duration_ms: row.get("duration_ms"),
                time_limit_seconds: row.get("time_limit_seconds"),
                transcript: row.get("transcript"),
                captions_url: row.get("captions_path"),
            },
            options,
            indicators,
        });
    }

    let attempts = recent_attempts(&db, &auth.0.user_id).await?;
    let confidence = weighted_confidence(&attempts);
    let response = DeepfakeChallengeSet {
        challenges,
        recommended_difficulty: recommended_difficulty(&attempts, confidence),
        confidence_score: (!attempts.is_empty()).then_some(confidence),
        attempt_count: total_attempts(&db, &auth.0.user_id).await?,
    };
    Ok(Json(serde_json::to_value(response).map_err(|error| {
        ServerError::Internal(error.to_string())
    })?))
}

async fn indicator_breakdown<'e, E>(
    executor: E,
    challenge_id: Uuid,
    selected: &HashSet<Uuid>,
    selected_locale: &str,
) -> Result<IndicatorBreakdown, ServerError>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    let rows = sqlx::query(
        r#"SELECT indicator.id, indicator.is_present, i18n.label, i18n.explanation
           FROM deepfake_indicators indicator
           JOIN deepfake_indicators_i18n i18n
             ON i18n.indicator_id = indicator.id AND i18n.locale = $2
           WHERE indicator.challenge_id = $1
           ORDER BY indicator.order_index"#,
    )
    .bind(challenge_id)
    .bind(selected_locale)
    .fetch_all(executor)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;

    let mut correctly_identified = Vec::new();
    let mut missed = Vec::new();
    let mut false_positives = Vec::new();
    for row in rows {
        let id: Uuid = row.get("id");
        let is_present: bool = row.get("is_present");
        let item = IndicatorResult {
            id,
            label: row.get("label"),
            explanation: row.get("explanation"),
        };
        match (selected.contains(&id), is_present) {
            (true, true) => correctly_identified.push(item),
            (false, true) => missed.push(item),
            (true, false) => false_positives.push(item),
            (false, false) => {}
        }
    }
    Ok(IndicatorBreakdown {
        correctly_identified,
        missed,
        false_positives,
    })
}

async fn build_response(
    db: &PgPool,
    attempt_id: Uuid,
    selected_locale: &str,
) -> Result<DeepfakeVerdictResponse, ServerError> {
    let attempt = sqlx::query(
        r#"SELECT attempt.user_id, attempt.challenge_id, attempt.is_correct, attempt.score,
                  attempt.confidence_after
           FROM deepfake_attempts attempt WHERE attempt.id = $1"#,
    )
    .bind(attempt_id)
    .fetch_one(db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    let user_id: String = attempt.get("user_id");
    let challenge_id: Uuid = attempt.get("challenge_id");
    let correct_option_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM challenge_options WHERE challenge_id = $1 AND is_correct = true LIMIT 1",
    )
    .bind(challenge_id)
    .fetch_one(db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    let selected = sqlx::query_scalar(
        "SELECT indicator_id FROM deepfake_attempt_indicators WHERE attempt_id = $1",
    )
    .bind(attempt_id)
    .fetch_all(db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?
    .into_iter()
    .collect::<HashSet<Uuid>>();
    let breakdown = indicator_breakdown(db, challenge_id, &selected, selected_locale).await?;
    let attempts = recent_attempts(db, &user_id).await?;
    let is_correct: bool = attempt.get("is_correct");
    let summary = match (selected_locale, is_correct) {
        ("pt", true) => {
            "Veredito correto. Compare os sinais identificados e os que passaram despercebidos."
        }
        ("pt", false) => {
            "Veredito incorreto. Reveja os sinais em conjunto; nenhum indicador isolado é prova."
        }
        (_, true) => {
            "Correct verdict. Compare the indicators you identified with those you missed."
        }
        _ => "Incorrect verdict. Review the clues together; no single indicator is proof.",
    };
    Ok(DeepfakeVerdictResponse {
        attempt_id,
        is_correct,
        score: attempt.get("score"),
        correct_option_id,
        confidence_score: attempt.get("confidence_after"),
        attempt_count: total_attempts(db, &user_id).await?,
        next_difficulty: recommended_difficulty(&attempts, attempt.get("confidence_after")),
        indicator_breakdown: breakdown,
        deterministic_summary: summary.into(),
    })
}

#[utoipa::path(
    post,
    path = "/api/v1/challenges",
    request_body = SubmitDeepfakeVerdict,
    responses((status = 200, description = "Verdict scored", body = DeepfakeVerdictResponse)),
    security(("bearer_auth" = [])),
    tag = "challenges"
)]
pub async fn submit_deepfake_verdict(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<SubmitDeepfakeVerdict>,
) -> Result<Json<DeepfakeVerdictResponse>, ServerError> {
    if body.selected_indicator_ids.len() > 12 {
        return Err(ServerError::BadRequest(
            "Too many indicators selected".into(),
        ));
    }
    if body.elapsed_ms < 0 || body.elapsed_ms > 300_000 {
        return Err(ServerError::BadRequest("Invalid elapsed time".into()));
    }
    let selected_locale = locale(Some(&body.locale));
    if let Some(existing_id) = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM deepfake_attempts WHERE user_id = $1 AND client_attempt_id = $2",
    )
    .bind(&auth.0.user_id)
    .bind(body.client_attempt_id)
    .fetch_optional(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?
    {
        return Ok(Json(
            build_response(&db, existing_id, selected_locale).await?,
        ));
    }

    let mut tx: Transaction<'_, Postgres> = db
        .begin()
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    let challenge = sqlx::query(
        r#"SELECT challenge.difficulty
           FROM challenges challenge
           JOIN challenge_categories category ON category.id = challenge.category_id
           JOIN deepfake_media media ON media.challenge_id = challenge.id
           WHERE challenge.id = $1 AND category.slug = 'deepfakes' AND challenge.is_published = true"#,
    )
    .bind(body.challenge_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?
    .ok_or_else(|| ServerError::BadRequest("Invalid deepfake challenge".into()))?;
    let _difficulty: i32 = challenge.get("difficulty");

    let is_correct = if body.timed_out {
        if body.option_id.is_some() {
            return Err(ServerError::BadRequest(
                "Timed-out attempts cannot include a verdict".into(),
            ));
        }
        false
    } else {
        let option_id = body
            .option_id
            .ok_or_else(|| ServerError::BadRequest("Verdict is required".into()))?;
        sqlx::query_scalar::<_, bool>(
            "SELECT is_correct FROM challenge_options WHERE id = $1 AND challenge_id = $2",
        )
        .bind(option_id)
        .bind(body.challenge_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?
        .ok_or_else(|| ServerError::BadRequest("Invalid verdict option".into()))?
    };

    let available_indicators =
        sqlx::query_scalar::<_, Uuid>("SELECT id FROM deepfake_indicators WHERE challenge_id = $1")
            .bind(body.challenge_id)
            .fetch_all(&mut *tx)
            .await
            .map_err(|error| ServerError::Internal(error.to_string()))?
            .into_iter()
            .collect::<HashSet<_>>();
    let selected = body
        .selected_indicator_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>();
    if selected.len() != body.selected_indicator_ids.len()
        || !selected.iter().all(|id| available_indicators.contains(id))
    {
        return Err(ServerError::BadRequest(
            "Invalid indicator selection".into(),
        ));
    }

    let attempt_id = Uuid::new_v4();
    sqlx::query(
        r#"INSERT INTO deepfake_attempts
           (id, client_attempt_id, user_id, challenge_id, selected_option_id, timed_out,
            elapsed_ms, is_correct, score, confidence_after, locale)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,0,$10)"#,
    )
    .bind(attempt_id)
    .bind(body.client_attempt_id)
    .bind(&auth.0.user_id)
    .bind(body.challenge_id)
    .bind(body.option_id)
    .bind(body.timed_out)
    .bind(body.elapsed_ms)
    .bind(is_correct)
    .bind(if is_correct { 100_i16 } else { 0_i16 })
    .bind(selected_locale)
    .execute(&mut *tx)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;

    for indicator_id in &selected {
        sqlx::query(
            "INSERT INTO deepfake_attempt_indicators (attempt_id, indicator_id) VALUES ($1,$2)",
        )
        .bind(attempt_id)
        .bind(indicator_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    }

    let attempts = recent_attempts(&mut *tx, &auth.0.user_id).await?;
    let confidence = weighted_confidence(&attempts);
    sqlx::query("UPDATE deepfake_attempts SET confidence_after = $1 WHERE id = $2")
        .bind(confidence)
        .bind(attempt_id)
        .execute(&mut *tx)
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;

    sqlx::query(
        r#"INSERT INTO user_challenge_progress
           (user_id, challenge_id, selected_option_id, is_completed, completed_at, updated_at)
           VALUES ($1,$2,$3,true,NOW(),NOW())
           ON CONFLICT (user_id, challenge_id) DO UPDATE SET
             selected_option_id = EXCLUDED.selected_option_id, is_completed = true,
             completed_at = NOW(), updated_at = NOW()"#,
    )
    .bind(&auth.0.user_id)
    .bind(body.challenge_id)
    .bind(body.option_id)
    .execute(&mut *tx)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;

    if let Some(option_id) = body.option_id {
        sqlx::query(
            r#"INSERT INTO challenge_choice_history
               (client_event_id, user_id, challenge_id, selected_option_id, is_correct, device_id, occurred_at)
               VALUES ($1,$2,$3,$4,$5,'deepfake-challenge',NOW())
               ON CONFLICT (client_event_id) DO NOTHING"#,
        )
        .bind(body.client_attempt_id)
        .bind(&auth.0.user_id)
        .bind(body.challenge_id)
        .bind(option_id)
        .bind(is_correct)
        .execute(&mut *tx)
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    }
    tx.commit()
        .await
        .map_err(|error| ServerError::Internal(error.to_string()))?;
    Ok(Json(
        build_response(&db, attempt_id, selected_locale).await?,
    ))
}

fn require_internal_token(headers: &HeaderMap) -> Result<(), ServerError> {
    let expected = std::env::var("ZEROCLAW_INTERNAL_TOKEN").map_err(|_| {
        ServerError::ServiceUnavailable("Internal AI authentication is not configured".into())
    })?;
    let supplied = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    if supplied != Some(expected.as_str()) {
        return Err(ServerError::Unauthorized);
    }
    Ok(())
}

#[utoipa::path(
    get,
    path = "/api/v1/internal/deepfakes/attempts/{id}/context",
    params(("id" = Uuid, Path)),
    responses((status = 200, description = "AI-safe attempt context", body = DeepfakeAttemptContext)),
    tag = "challenges"
)]
pub async fn get_deepfake_attempt_context(
    State(db): State<Db>,
    Path(attempt_id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<Json<DeepfakeAttemptContext>, ServerError> {
    require_internal_token(&headers)?;
    let row = sqlx::query(
        r#"SELECT attempt.user_id, attempt.challenge_id, attempt.selected_option_id,
                  attempt.is_correct, attempt.timed_out, attempt.confidence_after, attempt.locale,
                  COALESCE(i18n.title, challenge.title) AS title, media.creation_method,
                  media.media_kind, media.analysis_metadata
           FROM deepfake_attempts attempt
           JOIN challenges challenge ON challenge.id = attempt.challenge_id
           JOIN deepfake_media media ON media.challenge_id = challenge.id
           LEFT JOIN challenges_i18n i18n
             ON i18n.challenge_id = challenge.id AND i18n.locale = attempt.locale
           WHERE attempt.id = $1"#,
    )
    .bind(attempt_id)
    .fetch_optional(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?
    .ok_or_else(|| ServerError::NotFound("Attempt not found".into()))?;
    let challenge_id: Uuid = row.get("challenge_id");
    let selected_option_id: Option<Uuid> = row.get("selected_option_id");
    let option_rows = sqlx::query(
        r#"SELECT id, content, is_correct FROM challenge_options WHERE challenge_id = $1"#,
    )
    .bind(challenge_id)
    .fetch_all(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    let selected_verdict = option_rows
        .iter()
        .find(|option| Some(option.get::<Uuid, _>("id")) == selected_option_id)
        .map(|option| option.get("content"));
    let correct_verdict = option_rows
        .iter()
        .find(|option| option.get::<bool, _>("is_correct"))
        .map(|option| option.get("content"))
        .ok_or_else(|| ServerError::Internal("Challenge has no correct verdict".into()))?;
    let selected = sqlx::query_scalar::<_, Uuid>(
        "SELECT indicator_id FROM deepfake_attempt_indicators WHERE attempt_id = $1",
    )
    .bind(attempt_id)
    .fetch_all(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?
    .into_iter()
    .collect::<HashSet<_>>();
    let selected_locale: String = row.get("locale");
    let breakdown = indicator_breakdown(&db, challenge_id, &selected, &selected_locale).await?;
    let user_id: String = row.get("user_id");
    let attempts = recent_attempts(&db, &user_id).await?;
    let confidence: i16 = row.get("confidence_after");
    Ok(Json(DeepfakeAttemptContext {
        attempt_id,
        locale: selected_locale,
        title: row.get("title"),
        selected_verdict,
        correct_verdict,
        is_correct: row.get("is_correct"),
        timed_out: row.get("timed_out"),
        creation_method: row.get("creation_method"),
        media_kind: row.get("media_kind"),
        analysis_metadata: row.get("analysis_metadata"),
        confidence_score: confidence,
        next_difficulty: recommended_difficulty(&attempts, confidence),
        indicator_breakdown: breakdown,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confidence_is_difficulty_weighted() {
        assert_eq!(weighted_confidence(&[(true, 5), (false, 1)]), 67);
        assert_eq!(weighted_confidence(&[]), 0);
    }

    #[test]
    fn difficulty_moves_only_one_level() {
        assert_eq!(recommended_difficulty(&[(true, 2), (true, 2)], 90), 3);
        assert_eq!(recommended_difficulty(&[(false, 3), (false, 3)], 70), 2);
        assert_eq!(recommended_difficulty(&[(true, 4), (false, 4)], 65), 4);
    }
}

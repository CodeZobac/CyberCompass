use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{db::Db, error::ServerError, middleware::Auth, models::disinformation::*};

async fn finalize_disinformation(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
    user_id: &str,
    expected_post_count: i16,
) -> Result<(), ServerError> {
    let interaction_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM disinformation_interactions WHERE session_id=$1",
    )
    .bind(id)
    .fetch_one(&mut **transaction)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    if interaction_count != i64::from(expected_post_count) {
        return Ok(());
    }

    sqlx::query(r#"UPDATE simulation_sessions SET status='completed', competency_score=stats.score,
        longest_streak=stats.best, harmful_amplification=stats.impact, completed_at=NOW(),
        result_report=jsonb_build_object('overallScore',stats.score,'longestStreak',stats.best,
            'harmfulAmplification',stats.impact,'interactionCount',$3::smallint), updated_at=NOW()
        FROM (SELECT ROUND(AVG(item_score))::smallint score, MAX(streak)::smallint best,
                     SUM(amplification_delta)::smallint impact FROM disinformation_interactions WHERE session_id=$1) stats
        WHERE id=$1 AND user_id=$2 AND status IN ('active','completed')"#)
        .bind(id).bind(user_id).bind(expected_post_count).execute(&mut **transaction).await
        .map_err(|error| ServerError::Internal(error.to_string()))?;

    sqlx::query(
        r#"INSERT INTO user_achievements (user_id,achievement_type,achievement_name,achievement_description,metadata)
           VALUES ($1,'milestone','first_simulation','Completed a first simulation','{"key":"first_simulation","source":"simulation"}'::jsonb)
           ON CONFLICT (user_id,achievement_type,achievement_name) DO NOTHING"#,
    ).bind(user_id).execute(&mut **transaction).await.map_err(|error| ServerError::Internal(error.to_string()))?;

    let stats = sqlx::query_as::<_, (i16, i16, i16)>(
        "SELECT competency_score,longest_streak,harmful_amplification FROM simulation_sessions WHERE id=$1",
    ).bind(id).fetch_one(&mut **transaction).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    if stats.0 >= 80 {
        sqlx::query(
            r#"INSERT INTO user_achievements (user_id,achievement_type,achievement_name,achievement_description,metadata)
               VALUES ($1,'milestone','strong_simulation_score','Scored 80 or higher in a simulation','{"key":"strong_simulation_score","source":"simulation"}'::jsonb)
               ON CONFLICT (user_id,achievement_type,achievement_name) DO NOTHING"#,
        ).bind(user_id).execute(&mut **transaction).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    }
    if stats.1 >= 3 && stats.2 <= 0 {
        sqlx::query(
            r#"INSERT INTO user_achievements (user_id,achievement_type,achievement_name,achievement_description,metadata)
               VALUES ($1,'milestone','signal_guardian','Built a detection streak without harmful amplification','{"key":"signal_guardian","source":"simulation"}'::jsonb)
               ON CONFLICT (user_id,achievement_type,achievement_name) DO NOTHING"#,
        ).bind(user_id).execute(&mut **transaction).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    }
    Ok(())
}

fn action_score(credibility: &str, action: &str) -> Option<(i16, i16)> {
    let score = match (credibility, action) {
        ("misleading", "report") => 80,
        ("misleading", "scroll_past") => 65,
        ("misleading", "like" | "share") => 0,
        ("credible", "like") => 80,
        ("credible", "share") => 75,
        ("credible", "scroll_past") => 70,
        ("credible", "report") => 0,
        ("ambiguous", "scroll_past") => 80,
        ("ambiguous", "report") => 40,
        ("ambiguous", "like" | "share") => 15,
        _ => return None,
    };
    let amplification = match (credibility, action) {
        ("misleading", "share") => 18,
        ("misleading", "like") => 8,
        ("misleading", "scroll_past") => -5,
        ("misleading", "report") => -12,
        ("ambiguous", "share") => 8,
        ("ambiguous", "like") => 4,
        ("ambiguous", "scroll_past") => -2,
        ("ambiguous", "report") => -4,
        _ => 0,
    };
    Some((score, amplification))
}

#[utoipa::path(post, path = "/api/v1/simulations/disinformation", request_body = CreateDisinformationSimulationRequest,
    responses((status = 201, body = DisinformationSimulationSession)), security(("bearer_auth" = [])), tag = "simulations")]
pub async fn create_disinformation_simulation(
    State(db): State<Db>,
    Auth(user): Auth,
    Json(request): Json<CreateDisinformationSimulationRequest>,
) -> Result<(StatusCode, Json<DisinformationSimulationSession>), ServerError> {
    if !matches!(request.locale.as_deref().unwrap_or("en"), "en" | "pt") {
        return Err(ServerError::BadRequest("Unsupported locale".into()));
    }
    if !matches!(request.post_count, 3 | 5 | 8) {
        return Err(ServerError::BadRequest(
            "Post count must be 3, 5, or 8".into(),
        ));
    }
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM challenges c JOIN challenge_categories cc ON cc.id=c.category_id WHERE c.id=$1 AND cc.slug='disinformation')"
    ).bind(request.scenario_id).fetch_one(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?;
    if !exists {
        return Err(ServerError::BadRequest(
            "Unknown disinformation scenario".into(),
        ));
    }
    let id = Uuid::new_v4();
    let mut transaction = db.begin().await.map_err(|error| ServerError::Internal(error.to_string()))?;
    sqlx::query(
        "UPDATE simulation_sessions SET status='abandoned', updated_at=NOW() WHERE user_id=$1 AND simulation_type='disinformation' AND status='active'",
    ).bind(&user.user_id).execute(&mut *transaction).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    let session = sqlx::query_as::<_, DisinformationSimulationSession>(
        r#"INSERT INTO simulation_sessions (id,user_id,scenario_id,simulation_type,challenge_id,simulation_locale,expected_post_count)
           VALUES ($1,$2,$3,'disinformation',$4,$5,$6)
           RETURNING id, challenge_id AS scenario_id, status, expected_post_count::bigint AS post_count, created_at"#,
    )
    .bind(id)
    .bind(user.user_id)
    .bind(request.scenario_id.to_string())
    .bind(request.scenario_id)
    .bind(request.locale.as_deref().unwrap_or("en"))
    .bind(request.post_count)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;
    transaction.commit().await.map_err(|error| ServerError::Internal(error.to_string()))?;
    Ok((StatusCode::CREATED, Json(session)))
}

#[utoipa::path(post, path = "/api/v1/simulations/{id}/interactions", params(("id" = Uuid, Path)),
    request_body = RecordDisinformationInteractionRequest, responses((status = 201, body = DisinformationInteraction)),
    security(("bearer_auth" = [])), tag = "simulations")]
pub async fn record_disinformation_interaction(
    State(db): State<Db>,
    Auth(user): Auth,
    Path(id): Path<Uuid>,
    Json(request): Json<RecordDisinformationInteractionRequest>,
) -> Result<(StatusCode, Json<DisinformationInteraction>), ServerError> {
    if request.post_id.is_empty()
        || request.post_id.len() > 128
        || !(1..=8).contains(&request.sequence)
        || !(0..=3_600_000).contains(&request.elapsed_ms)
        || request.explanation.len() > 4000
        || !request.cues.is_array()
        || request.post_snapshot.to_string().len() > 32_768
    {
        return Err(ServerError::BadRequest("Invalid interaction".into()));
    }
    let (base_score, amplification_delta) = action_score(&request.credibility, &request.action)
        .ok_or_else(|| ServerError::BadRequest("Invalid credibility or action".into()))?;
    let mut transaction = db.begin().await.map_err(|error| ServerError::Internal(error.to_string()))?;
    let session_state = sqlx::query_as::<_, (i16, String)>(
        "SELECT expected_post_count,status FROM simulation_sessions WHERE id=$1 AND user_id=$2 AND simulation_type='disinformation' AND status IN ('active','completed')"
    ).bind(id).bind(&user.user_id).fetch_optional(&mut *transaction).await.map_err(|e| ServerError::Internal(e.to_string()))?
      .ok_or_else(|| ServerError::NotFound("Active simulation not found".into()))?;
    let expected_post_count = session_state.0;
    if request.sequence > expected_post_count {
        return Err(ServerError::BadRequest(
            "Post exceeds the configured run length".into(),
        ));
    }
    if let Some(existing) = sqlx::query_as::<_, DisinformationInteraction>(
        "SELECT post_id,sequence,credibility,action,elapsed_ms,base_score,streak,streak_bonus,item_score,amplification_delta,explanation,cues FROM disinformation_interactions WHERE session_id=$1 AND post_id=$2"
    ).bind(id).bind(&request.post_id).fetch_optional(&mut *transaction).await.map_err(|e| ServerError::Internal(e.to_string()))? {
        finalize_disinformation(&mut transaction, id, &user.user_id, expected_post_count).await?;
        transaction.commit().await.map_err(|error| ServerError::Internal(error.to_string()))?;
        return Ok((StatusCode::OK, Json(existing)));
    }
    if session_state.1 == "completed" {
        return Err(ServerError::NotFound("Completed simulation interaction not found".into()));
    }
    let prior_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM disinformation_interactions WHERE session_id=$1",
    )
    .bind(id)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;
    if i64::from(request.sequence) != prior_count + 1 {
        return Err(ServerError::BadRequest(
            "Interactions must be recorded in feed order".into(),
        ));
    }
    let prior_streak = sqlx::query_scalar::<_, i16>(
        "SELECT streak FROM disinformation_interactions WHERE session_id=$1 ORDER BY sequence DESC LIMIT 1"
    ).bind(id).fetch_optional(&mut *transaction).await.map_err(|e| ServerError::Internal(e.to_string()))?.unwrap_or(0);
    let streak = if base_score >= 60 {
        prior_streak + 1
    } else {
        0
    };
    let streak_bonus = if streak > 0 {
        ((streak - 1) * 5).min(20)
    } else {
        0
    };
    let item_score = (base_score + streak_bonus).min(100);
    let interaction = sqlx::query_as::<_, DisinformationInteraction>(
        r#"INSERT INTO disinformation_interactions
           (id,session_id,post_id,sequence,credibility,action,elapsed_ms,base_score,streak,streak_bonus,item_score,amplification_delta,explanation,cues,post_snapshot)
           VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)
           RETURNING post_id,sequence,credibility,action,elapsed_ms,base_score,streak,streak_bonus,item_score,amplification_delta,explanation,cues"#
    ).bind(Uuid::new_v4()).bind(id).bind(request.post_id).bind(request.sequence).bind(request.credibility)
      .bind(request.action).bind(request.elapsed_ms).bind(base_score).bind(streak).bind(streak_bonus)
      .bind(item_score).bind(amplification_delta).bind(request.explanation).bind(request.cues).bind(request.post_snapshot)
      .fetch_one(&mut *transaction).await.map_err(|e| ServerError::BadRequest(e.to_string()))?;
    finalize_disinformation(&mut transaction, id, &user.user_id, expected_post_count).await?;
    transaction.commit().await.map_err(|error| ServerError::Internal(error.to_string()))?;
    Ok((StatusCode::CREATED, Json(interaction)))
}

#[utoipa::path(get, path = "/api/v1/simulations/{id}/results", params(("id" = Uuid, Path)),
    responses((status = 200, body = DisinformationResult)), security(("bearer_auth" = [])), tag = "simulations")]
pub async fn get_disinformation_results(
    State(db): State<Db>,
    Auth(user): Auth,
    Path(id): Path<Uuid>,
) -> Result<Json<DisinformationResult>, ServerError> {
    let session = sqlx::query_as::<_, (String, i16, i16, i16, String)>(
        "SELECT status,competency_score,longest_streak,harmful_amplification,simulation_locale FROM simulation_sessions WHERE id=$1 AND user_id=$2 AND simulation_type='disinformation'"
    ).bind(id).bind(user.user_id).fetch_optional(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?
      .ok_or_else(|| ServerError::NotFound("Simulation not found".into()))?;
    let interactions = sqlx::query_as::<_, DisinformationInteraction>(
        "SELECT post_id,sequence,credibility,action,elapsed_ms,base_score,streak,streak_bonus,item_score,amplification_delta,explanation,cues FROM disinformation_interactions WHERE session_id=$1 ORDER BY sequence"
    ).bind(id).fetch_all(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?;
    let average_reaction_ms = if interactions.is_empty() {
        0
    } else {
        interactions
            .iter()
            .map(|i| i.elapsed_ms as i64)
            .sum::<i64>() as i32
            / interactions.len() as i32
    };
    let correct = interactions.iter().filter(|i| i.base_score >= 60).count();
    let detection_accuracy = if interactions.is_empty() {
        0
    } else {
        ((correct * 100) / interactions.len()) as i16
    };
    let timing_insight = match (session.4.as_str(), average_reaction_ms) {
        ("pt", 0..=2499) => "As suas escolhas foram muito rápidas. Reveja se publicações emotivas provocaram envolvimento impulsivo.",
        ("pt", 12001..) => "Demorou algum tempo a analisar as alegações e os comentários antes de agir.",
        ("pt", _) => "Equilibrou a verificação cuidadosa com decisões atempadas.",
        (_, 0..=2499) => "Your choices were very quick. Review whether high-arousal posts prompted impulsive engagement.",
        (_, 12001..) => "You took time to inspect claims and comments before acting.",
        _ => "You balanced deliberate checking with timely decisions.",
    }.to_string();
    Ok(Json(DisinformationResult {
        session_id: id,
        status: session.0,
        overall_score: session.1,
        detection_accuracy,
        longest_streak: session.2,
        harmful_amplification: session.3,
        average_reaction_ms,
        timing_insight,
        interactions,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scores_actions_and_impact() {
        assert_eq!(action_score("misleading", "report"), Some((80, -12)));
        assert_eq!(action_score("misleading", "share"), Some((0, 18)));
        assert_eq!(action_score("credible", "like"), Some((80, 0)));
        assert!(action_score("unknown", "report").is_none());
    }
}

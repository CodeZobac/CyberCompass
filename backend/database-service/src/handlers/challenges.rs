use axum::{
    extract::{Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::db::Db;
use crate::middleware::Auth;
use crate::models::challenge::*;
use crate::ServerError;

#[derive(Debug, Deserialize)]
pub struct CategoryQuery {
    pub category: Option<String>,
    pub locale: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/challenges/catalog",
    params(
        ("category" = Option<String>, Query, description = "Category slug"),
        ("locale" = Option<String>, Query, description = "Locale code, default en"),
    ),
    responses(
        (status = 200, description = "Public localized challenge catalog", body = ChallengeCatalogResponse),
        (status = 400, description = "Category parameter is required"),
    ),
    tag = "challenges"
)]
pub async fn get_challenge_catalog(
    State(db): State<Db>,
    Query(params): Query<CategoryQuery>,
) -> Result<impl IntoResponse, ServerError> {
    let locale = params.locale.as_deref().unwrap_or("en");
    let category_slug = params
        .category
        .ok_or_else(|| ServerError::BadRequest("Category parameter is required".into()))?;

    let category_id = sqlx::query_scalar!(
        r#"SELECT id FROM challenge_categories WHERE slug = $1"#,
        category_slug
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let Some(category_id) = category_id else {
        return Ok(Json(ChallengeCatalogResponse {
            challenges: Vec::new(),
        }));
    };

    let challenges = sqlx::query_as::<_, Challenge>(
        r#"SELECT id, category_id, title, description, difficulty, order_index, created_at, updated_at
           FROM challenges WHERE category_id = $1 AND is_published = true ORDER BY order_index"#,
    )
    .bind(category_id)
    .fetch_all(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let mut catalog = Vec::with_capacity(challenges.len());
    for challenge in challenges {
        let i18n = sqlx::query_as!(
            ChallengeI18n,
            r#"SELECT id, challenge_id, locale, title, description, created_at, updated_at
               FROM challenges_i18n WHERE challenge_id = $1 AND locale = $2"#,
            challenge.id,
            locale
        )
        .fetch_optional(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?;

        catalog.push(ChallengeCatalogItem {
            id: challenge.id,
            category_id: challenge.category_id,
            localized_title: i18n
                .as_ref()
                .map(|item| item.title.clone())
                .unwrap_or(challenge.title),
            localized_description: i18n
                .as_ref()
                .and_then(|item| item.description.clone())
                .or(challenge.description),
            locale: locale.to_string(),
            difficulty: challenge.difficulty,
            order_index: challenge.order_index,
            created_at: challenge.created_at,
            updated_at: challenge.updated_at,
        });
    }

    Ok(Json(ChallengeCatalogResponse {
        challenges: catalog,
    }))
}

#[utoipa::path(
    get,
    path = "/api/challenges",
    params(
        ("category" = Option<String>, Query, description = "Category slug"),
        ("locale" = Option<String>, Query, description = "Locale code, default en"),
    ),
    responses(
        (status = 200, description = "List of challenges", body = Vec<ChallengeWithI18n>),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_challenges(
    _auth: Auth,
    State(db): State<Db>,
    Query(params): Query<CategoryQuery>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let locale = params.locale.as_deref().unwrap_or("en");

    let category_slug = match params.category {
        Some(slug) => slug,
        None => {
            return Err(ServerError::BadRequest(
                "Category parameter is required".into(),
            ))
        }
    };

    let category_row = sqlx::query_scalar!(
        r#"SELECT id FROM challenge_categories WHERE slug = $1"#,
        category_slug
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let category_id = match category_row {
        Some(id) => id,
        None => return Ok(Json(serde_json::json!({ "challenges": [] }))),
    };

    let challenges = sqlx::query_as::<_, Challenge>(
        r#"SELECT id, category_id, title, description, difficulty, order_index, created_at, updated_at
           FROM challenges WHERE category_id = $1 AND is_published = true ORDER BY order_index"#,
    )
    .bind(category_id)
    .fetch_all(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let mut result = Vec::new();
    for challenge in challenges {
        let i18n = sqlx::query_as!(
            ChallengeI18n,
            r#"SELECT id, challenge_id, locale, title, description, created_at, updated_at
               FROM challenges_i18n WHERE challenge_id = $1 AND locale = $2"#,
            challenge.id,
            locale
        )
        .fetch_optional(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?;

        let options = sqlx::query_as!(
            ChallengeOption,
            r#"SELECT id, challenge_id, content, is_correct, created_at, updated_at
               FROM challenge_options WHERE challenge_id = $1"#,
            challenge.id
        )
        .fetch_all(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?;

        let mut options_with_i18n = Vec::new();
        for option in &options {
            let opt_i18n = sqlx::query_as!(
                ChallengeOptionI18n,
                r#"SELECT id, option_id, locale, content, created_at, updated_at
                   FROM challenge_options_i18n WHERE option_id = $1 AND locale = $2"#,
                option.id,
                locale
            )
            .fetch_optional(&db)
            .await
            .map_err(|e| ServerError::Internal(e.to_string()))?;

            options_with_i18n.push(ChallengeOptionWithI18n {
                localized_content: opt_i18n
                    .as_ref()
                    .map(|i| i.content.clone())
                    .unwrap_or_else(|| option.content.clone()),
                locale: locale.to_string(),
                option: option.clone(),
            });
        }

        result.push(ChallengeWithI18n {
            localized_title: i18n
                .as_ref()
                .map(|i| i.title.clone())
                .unwrap_or_else(|| challenge.title.clone()),
            localized_description: i18n
                .as_ref()
                .and_then(|i| i.description.clone())
                .or_else(|| challenge.description.clone()),
            locale: locale.to_string(),
            options: options_with_i18n,
            challenge,
        });
    }

    Ok(Json(serde_json::json!({ "challenges": result })))
}

#[utoipa::path(
    get, path = "/api/v1/challenges",
    params(("category" = Option<String>, Query), ("locale" = Option<String>, Query)),
    responses((status = 200, description = "Localized challenge metadata")),
    security(("bearer_auth" = [])), tag = "challenges"
)]
pub async fn get_challenges_v1(
    auth: Auth,
    State(db): State<Db>,
    Query(params): Query<CategoryQuery>,
) -> Result<Json<serde_json::Value>, ServerError> {
    if params.category.as_deref() == Some("deepfakes") {
        return super::deepfake::get_deepfake_challenges(
            auth,
            State(db),
            Query(super::deepfake::DeepfakeQuery {
                locale: params.locale,
            }),
        )
        .await;
    }
    get_challenges(auth, State(db), Query(params)).await
}

#[utoipa::path(
    post,
    path = "/api/challenges",
    request_body = RecordProgressRequest,
    responses(
        (status = 200, description = "Progress recorded", body = RecordProgressResponse),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn record_progress(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<RecordProgressRequest>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let selected_option = sqlx::query_scalar!(
        r#"SELECT is_correct FROM challenge_options WHERE id = $1 AND challenge_id = $2"#,
        body.option_id,
        body.challenge_id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?
    .ok_or(ServerError::BadRequest(
        "Invalid option or challenge".into(),
    ))?;

    let is_correct = selected_option;

    let correct_option_id = if !is_correct {
        sqlx::query_scalar!(
            r#"SELECT id FROM challenge_options WHERE challenge_id = $1 AND is_correct = true LIMIT 1"#,
            body.challenge_id
        )
        .fetch_optional(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?
    } else {
        None
    };

    let existing = sqlx::query_scalar!(
        r#"SELECT id FROM user_challenge_progress WHERE user_id = $1 AND challenge_id = $2"#,
        user_id,
        body.challenge_id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    if existing.is_some() {
        sqlx::query!(
            r#"UPDATE user_challenge_progress
               SET selected_option_id = $1, is_completed = true, completed_at = NOW(), updated_at = NOW()
               WHERE user_id = $2 AND challenge_id = $3"#,
            body.option_id,
            user_id,
            body.challenge_id
        )
        .execute(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?;
    } else {
        sqlx::query!(
            r#"INSERT INTO user_challenge_progress (user_id, challenge_id, selected_option_id, is_completed, completed_at)
               VALUES ($1, $2, $3, true, NOW())"#,
            user_id,
            body.challenge_id,
            body.option_id
        )
        .execute(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?;
    }

    Ok(Json(RecordProgressResponse {
        is_correct,
        correct_option_id,
    }))
}

#[utoipa::path(
    post,
    path = "/api/challenges/submit",
    request_body = SubmitQuestionRequest,
    responses(
        (status = 200, description = "Question submitted", body = SubmitQuestionResponse),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn submit_question(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<SubmitQuestionRequest>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = if auth.0.user_id.is_empty() {
        None
    } else {
        Some(auth.0.user_id.clone())
    };

    let category_row = sqlx::query_scalar!(
        r#"SELECT id FROM challenge_categories WHERE slug = $1"#,
        body.category
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let mut options_json = Vec::new();
    for (i, opt) in body.options.iter().enumerate() {
        options_json.push(serde_json::json!({
            "content": opt,
            "is_correct": i == body.correct_answer
        }));
    }

    let id = Uuid::new_v4();
    sqlx::query!(
        r#"INSERT INTO pending_challenges (id, title, description, submitted_by_user_id, submitted_language, options, assigned_category_id, status)
           VALUES ($1, $2, $3, $4, $5, $6, $7, 'pending')"#,
        id,
        body.title,
        body.description,
        user_id,
        body.language,
        serde_json::Value::Array(options_json),
        category_row
    )
    .execute(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    Ok(Json(SubmitQuestionResponse {
        success: true,
        id,
        message: "Question submitted for review".into(),
    }))
}

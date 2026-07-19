use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::db::Db;
use crate::middleware::Auth;
use crate::models::profile::*;
use crate::ServerError;

#[utoipa::path(
    get,
    path = "/api/profile/analytics",
    responses(
        (status = 200, description = "Profile analytics", body = ProfileAnalytics),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_analytics(
    auth: Auth,
    State(db): State<Db>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = auth.0.user_id.clone();
    let analytics = super::analytics::calculate_analytics(&user_id, &db).await?;
    Ok(Json(analytics))
}

#[utoipa::path(
    get,
    path = "/api/profile/achievements",
    responses(
        (status = 200, description = "User achievements", body = Vec<UserAchievement>),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_achievements(
    auth: Auth,
    State(db): State<Db>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let achievements = sqlx::query_as!(
        UserAchievement,
        r#"SELECT id, user_id, achievement_type, achievement_name, achievement_description, earned_at, metadata as "metadata: _", created_at
           FROM user_achievements WHERE user_id = $1 ORDER BY earned_at DESC"#,
        user_id
    )
    .fetch_all(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    Ok(Json(achievements))
}

#[utoipa::path(
    post,
    path = "/api/profile/achievements",
    request_body = CreateAchievementRequest,
    responses(
        (status = 201, description = "Achievement created", body = UserAchievement),
        (status = 401, description = "Unauthorized"),
        (status = 409, description = "Achievement already earned"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_achievement(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<CreateAchievementRequest>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let existing = sqlx::query_scalar!(
        r#"SELECT id FROM user_achievements
           WHERE user_id = $1 AND achievement_type = $2 AND achievement_name = $3"#,
        user_id,
        body.achievement_type,
        body.achievement_name
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    if existing.is_some() {
        return Err(ServerError::Conflict("Achievement already earned".into()));
    }

    let metadata = body.metadata.unwrap_or(serde_json::json!({}));

    let achievement = sqlx::query_as!(
        UserAchievement,
        r#"INSERT INTO user_achievements (user_id, achievement_type, achievement_name, achievement_description, metadata)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, user_id, achievement_type, achievement_name, achievement_description, earned_at, metadata as "metadata: _", created_at"#,
        user_id,
        body.achievement_type,
        body.achievement_name,
        body.achievement_description,
        metadata
    )
    .fetch_one(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    Ok((axum::http::StatusCode::CREATED, Json(achievement)).into_response())
}

#[utoipa::path(
    post,
    path = "/api/profile/share",
    request_body = CreateShareLinkRequest,
    responses(
        (status = 200, description = "Share link created", body = CreateShareLinkResponse),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn create_share_link(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<CreateShareLinkRequest>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let token = Uuid::new_v4().to_string().replace('-', "");
    let days = body.expires_in_days.unwrap_or(30);

    sqlx::query!(
        r#"UPDATE profile_share_links SET is_active = false WHERE user_id = $1 AND is_active = true"#,
        user_id
    )
    .execute(&db)
    .await
    .ok();

    let row = sqlx::query!(
        r#"INSERT INTO profile_share_links (user_id, token, expires_at, is_active)
           VALUES ($1, $2, NOW() + INTERVAL '1 day' * $3, true)
           RETURNING id, token, expires_at, view_count, created_at"#,
        user_id,
        token,
        days as i32
    )
    .fetch_one(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let base_url = std::env::var("NEXTAUTH_URL").unwrap_or_else(|_| "http://localhost:3000".into());

    Ok(Json(CreateShareLinkResponse {
        share_url: format!("{}/en/profile/shared/{}", base_url, row.token),
        token: row.token,
        expires_at: row.expires_at,
        view_count: row.view_count,
    }))
}

#[utoipa::path(
    get,
    path = "/api/profile/share",
    responses(
        (status = 200, description = "User share links"),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_share_links(
    auth: Auth,
    State(db): State<Db>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let rows = sqlx::query!(
        r#"SELECT id, token, expires_at, view_count, created_at
           FROM profile_share_links WHERE user_id = $1 AND is_active = true ORDER BY created_at DESC"#,
        user_id
    )
    .fetch_all(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let base_url = std::env::var("NEXTAUTH_URL").unwrap_or_else(|_| "http://localhost:3000".into());

    let links: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|r| {
            serde_json::json!({
                "id": r.id,
                "shareUrl": format!("{}/en/profile/shared/{}", base_url, r.token),
                "token": r.token,
                "expiresAt": r.expires_at,
                "viewCount": r.view_count,
                "createdAt": r.created_at,
            })
        })
        .collect();

    Ok(Json(links))
}

#[utoipa::path(
    delete,
    path = "/api/profile/share",
    responses(
        (status = 200, description = "Share link deleted"),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_share_link(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<serde_json::Value>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;
    let token = body["token"].as_str().ok_or(ServerError::BadRequest("Token required".into()))?;

    sqlx::query!(
        r#"UPDATE profile_share_links SET is_active = false WHERE user_id = $1 AND token = $2"#,
        user_id,
        token
    )
    .execute(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "success": true })))
}

#[utoipa::path(
    get,
    path = "/api/profile/shared/{token}",
    params(
        ("token" = String, Path, description = "Share link token"),
    ),
    responses(
        (status = 200, description = "Shared profile data"),
        (status = 404, description = "Invalid or expired share link"),
        (status = 410, description = "Share link has expired"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_shared_profile(
    _auth: Auth,
    State(db): State<Db>,
    Path(token): Path<String>,
) -> Result<impl IntoResponse, ServerError> {
    let share = sqlx::query!(
        r#"SELECT sl.id, sl.user_id, sl.expires_at, sl.view_count, sl.created_at,
                  u.name, u.created_at as user_created_at
           FROM profile_share_links sl
           JOIN users u ON u.id = sl.user_id
           WHERE sl.token = $1 AND sl.is_active = true"#,
        token
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?
    .ok_or(ServerError::NotFound("Invalid or expired share link".into()))?;

    if share.expires_at < chrono::Utc::now() {
        return Err(ServerError::Gone("Share link has expired".into()));
    }

    sqlx::query!(
        r#"UPDATE profile_share_links SET view_count = view_count + 1 WHERE id = $1"#,
        share.id
    )
    .execute(&db)
    .await
    .ok();

    let analytics = super::analytics::calculate_analytics(&share.user_id, &db).await?;

    Ok(Json(serde_json::json!({
        "analytics": analytics,
        "userInfo": {
            "name": share.name,
            "joinDate": share.user_created_at,
        },
        "shareInfo": {
            "viewCount": share.view_count + 1,
            "expiresAt": share.expires_at,
            "createdAt": share.created_at,
        }
    })))
}

#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
pub struct ExportRequest {
    pub format: Option<String>,
}

#[utoipa::path(
    post,
    path = "/api/profile/export",
    request_body = ExportRequest,
    responses(
        (status = 200, description = "Profile export data"),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn export_profile(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<ExportRequest>,
) -> Result<axum::response::Response, ServerError> {
    let user_id = &auth.0.user_id;

    let analytics = super::analytics::calculate_analytics(user_id, &db).await?;

    let user = sqlx::query!(
        r#"SELECT name, email, created_at FROM users WHERE id = $1"#,
        user_id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let generated_at = chrono::Utc::now();
    let choices = sqlx::query_as::<_, (Uuid, Uuid, bool, chrono::DateTime<chrono::Utc>)>(
        "SELECT challenge_id, selected_option_id, is_correct, occurred_at FROM challenge_choice_history WHERE user_id=$1 ORDER BY occurred_at DESC",
    ).bind(user_id).fetch_all(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?;
    let simulations = sqlx::query_as::<_, (Uuid, String, String, i16, i16, chrono::DateTime<chrono::Utc>)>(
        "SELECT id, scenario_id, status, intervention_count, competency_score, updated_at FROM simulation_sessions WHERE user_id=$1 ORDER BY updated_at DESC",
    ).bind(user_id).fetch_all(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?;

    let export_data = serde_json::json!({
        "userInfo": {
            "name": user.as_ref().and_then(|u| u.name.as_deref()).unwrap_or("Unknown User"),
            "joinDate": user.as_ref().map(|u| u.created_at).unwrap_or_else(|| generated_at),
        },
        "analytics": analytics,
        "choiceHistory": choices.into_iter().map(|c| serde_json::json!({
            "challengeId": c.0, "selectedOptionId": c.1, "isCorrect": c.2, "occurredAt": c.3,
        })).collect::<Vec<_>>(),
        "simulations": simulations.into_iter().map(|s| serde_json::json!({
            "id": s.0, "scenarioId": s.1, "status": s.2, "interventionCount": s.3,
            "competencyScore": s.4, "updatedAt": s.5,
        })).collect::<Vec<_>>(),
        "generatedAt": generated_at,
    });

    let format = body.format.as_deref().unwrap_or("json");

    if format == "json" {
        let mut response = Json(export_data).into_response();
        response.headers_mut().insert(
            axum::http::header::CONTENT_DISPOSITION,
            format!(
                "attachment; filename=\"cyber-compass-profile-{}.json\"",
                generated_at.format("%Y-%m-%d")
            )
            .parse()
            .unwrap(),
        );
        Ok(response)
    } else { Ok(Json(export_data).into_response()) }
}

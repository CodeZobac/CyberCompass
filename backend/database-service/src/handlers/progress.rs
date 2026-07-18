use axum::{
    extract::State,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::db::Db;
use crate::middleware::Auth;
use crate::models::progress::MigrateDetail;
use crate::ServerError;

#[derive(Debug, Serialize, ToSchema)]
pub struct ProgressItem {
    pub challenge_id: Uuid,
    pub selected_option_id: Option<Uuid>,
    pub is_completed: bool,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProgressWithChallenge {
    #[serde(flatten)]
    pub progress: ProgressItem,
    pub challenge_title: Option<String>,
    pub challenge_category_id: Option<Uuid>,
}

#[utoipa::path(
    get,
    path = "/api/progress",
    responses(
        (status = 200, description = "User progress", body = Vec<ProgressWithChallenge>),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn get_progress(
    auth: Auth,
    State(db): State<Db>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let rows = sqlx::query!(
        r#"SELECT
            ucp.challenge_id,
            ucp.selected_option_id,
            ucp.is_completed,
            ucp.completed_at,
            ucp.created_at,
            ucp.updated_at,
            c.title as challenge_title,
            c.category_id as challenge_category_id
           FROM user_challenge_progress ucp
           JOIN challenges c ON c.id = ucp.challenge_id
           WHERE ucp.user_id = $1
           ORDER BY ucp.created_at DESC"#,
        user_id
    )
    .fetch_all(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let progress: Vec<ProgressWithChallenge> = rows
        .into_iter()
        .map(|r| ProgressWithChallenge {
            progress: ProgressItem {
                challenge_id: r.challenge_id,
                selected_option_id: r.selected_option_id,
                is_completed: r.is_completed,
                completed_at: r.completed_at,
                created_at: r.created_at,
                updated_at: r.updated_at,
            },
            challenge_title: Some(r.challenge_title),
            challenge_category_id: Some(r.challenge_category_id),
        })
        .collect();

    Ok(Json(progress))
}

#[derive(Debug, Deserialize)]
pub struct AnonymousProgressBody {
    pub session_id: String,
    pub challenge_id: Uuid,
    pub option_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct AnonymousProgressResult {
    pub success: bool,
    pub is_correct: bool,
}

pub async fn record_anonymous_progress(
    State(db): State<Db>,
    Json(body): Json<AnonymousProgressBody>,
) -> Result<impl IntoResponse, ServerError> {
    let is_correct = sqlx::query_scalar!(
        r#"SELECT is_correct FROM challenge_options WHERE id = $1 AND challenge_id = $2"#,
        body.option_id,
        body.challenge_id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?
    .unwrap_or(false);

    sqlx::query!(
        r#"INSERT INTO anonymous_progress (session_id, challenge_id, selected_option_id, is_completed, completed_at)
           VALUES ($1, $2, $3, true, NOW())
           ON CONFLICT (session_id, challenge_id) DO UPDATE
           SET selected_option_id = $3, is_completed = true, completed_at = NOW(), updated_at = NOW()"#,
        body.session_id,
        body.challenge_id,
        body.option_id
    )
    .execute(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    Ok(Json(AnonymousProgressResult {
        success: true,
        is_correct,
    }))
}

#[derive(Debug, Deserialize)]
pub struct MigrateProgressBody {
    pub session_id: String,
    pub anonymous_progress: Vec<MigrateItem>,
}

#[derive(Debug, Deserialize)]
pub struct MigrateItem {
    pub challenge_id: Uuid,
    pub selected_option_id: Option<Uuid>,
    pub is_completed: bool,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize)]
pub struct MigrateResult {
    pub migrated: i32,
    pub conflicts: i32,
    pub failed: i32,
    pub details: Vec<MigrateDetail>,
}

pub async fn migrate_anonymous_progress(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<MigrateProgressBody>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let mut migrated = 0i32;
    let mut conflicts = 0i32;
    let mut failed = 0i32;
    let mut details: Vec<MigrateDetail> = Vec::new();

    for item in body.anonymous_progress {
        let existing = sqlx::query_scalar!(
            r#"SELECT id FROM user_challenge_progress WHERE user_id = $1 AND challenge_id = $2"#,
            user_id,
            item.challenge_id
        )
        .fetch_optional(&db)
        .await;

        match existing {
            Ok(Some(_)) => {
                conflicts += 1;
                details.push(MigrateDetail {
                    challenge_id: item.challenge_id,
                    status: "conflict".into(),
                    reason: Some("Challenge already completed by this user".into()),
                });
            }
            Ok(None) => {
                let result = sqlx::query!(
                    r#"INSERT INTO user_challenge_progress (user_id, challenge_id, selected_option_id, is_completed, completed_at)
                       VALUES ($1, $2, $3, $4, $5)"#,
                    user_id,
                    item.challenge_id,
                    item.selected_option_id,
                    item.is_completed,
                    item.completed_at
                )
                .execute(&db)
                .await;

                match result {
                    Ok(_) => {
                        migrated += 1;
                        details.push(MigrateDetail {
                            challenge_id: item.challenge_id,
                            status: "migrated".into(),
                            reason: None,
                        });
                    }
                    Err(e) => {
                        failed += 1;
                        details.push(MigrateDetail {
                            challenge_id: item.challenge_id,
                            status: "failed".into(),
                            reason: Some(e.to_string()),
                        });
                    }
                }
            }
            Err(e) => {
                failed += 1;
                details.push(MigrateDetail {
                    challenge_id: item.challenge_id,
                    status: "failed".into(),
                    reason: Some(e.to_string()),
                });
            }
        }
    }

    sqlx::query!(
        r#"INSERT INTO progress_sync_log (user_id, session_id, sync_type, challenges_synced, conflicts_resolved)
           VALUES ($1, $2, 'migration', $3, $4)"#,
        user_id,
        body.session_id,
        migrated,
        conflicts
    )
    .execute(&db)
    .await
    .ok();

    Ok(Json(MigrateResult {
        migrated,
        conflicts,
        failed,
        details,
    }))
}

#[derive(Debug, Deserialize)]
pub struct BeaconSyncBody {
    #[serde(rename = "type")]
    pub sync_type: String,
    pub items: Vec<BeaconItem>,
}

#[derive(Debug, Deserialize)]
pub struct BeaconItem {
    pub session_id: String,
    pub challenge_id: Uuid,
    pub selected_option_id: Option<Uuid>,
    pub is_completed: bool,
}

#[derive(Debug, Serialize)]
pub struct BeaconSyncResult {
    pub success: bool,
    pub processed: i32,
    pub failed: i32,
    pub total: i32,
}

pub async fn beacon_sync(
    State(db): State<Db>,
    Json(body): Json<BeaconSyncBody>,
) -> Result<impl IntoResponse, ServerError> {
    let total = body.items.len() as i32;
    let mut processed = 0i32;
    let mut failed_count = 0i32;

    for item in &body.items {
        let result = sqlx::query!(
            r#"INSERT INTO anonymous_progress (session_id, challenge_id, selected_option_id, is_completed, completed_at)
               VALUES ($1, $2, $3, $4, NOW())
               ON CONFLICT (session_id, challenge_id) DO UPDATE
               SET selected_option_id = $3, is_completed = true, completed_at = NOW(), updated_at = NOW()"#,
            item.session_id,
            item.challenge_id,
            item.selected_option_id,
            item.is_completed
        )
        .execute(&db)
        .await;

        match result {
            Ok(_) => processed += 1,
            Err(_) => failed_count += 1,
        }
    }

    sqlx::query!(
        r#"INSERT INTO progress_sync_log (session_id, sync_type, challenges_synced)
           VALUES ($1, $2, $3)"#,
        body.items.first().map(|i| i.session_id.clone()).unwrap_or_default(),
        body.sync_type,
        processed
    )
    .execute(&db)
    .await
    .ok();

    Ok(Json(BeaconSyncResult {
        success: true,
        processed,
        failed: failed_count,
        total,
    }))
}

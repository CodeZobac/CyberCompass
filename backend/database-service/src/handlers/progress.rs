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
use crate::models::progress::{ChoiceHistoryItem, ChoiceResult, ProgressV1Response, RecordChoiceRequest, SyncProgressRequest, SyncProgressResponse};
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

#[utoipa::path(
    get,
    path = "/api/v1/progress",
    responses((status = 200, description = "Progress and immutable choice history", body = ProgressV1Response)),
    security(("bearer_auth" = [])), tag = "progress"
)]
pub async fn get_progress_v1(
    auth: Auth,
    State(db): State<Db>,
) -> Result<Json<ProgressV1Response>, ServerError> {
    let user_id = &auth.0.user_id;
    let rows = sqlx::query_as::<_, (Uuid, Option<Uuid>, bool, Option<chrono::DateTime<chrono::Utc>>, chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>, String, Uuid)>(
        r#"SELECT ucp.challenge_id, ucp.selected_option_id, ucp.is_completed, ucp.completed_at,
                  ucp.created_at, ucp.updated_at, c.title, c.category_id
           FROM user_challenge_progress ucp JOIN challenges c ON c.id = ucp.challenge_id
           WHERE ucp.user_id = $1 ORDER BY ucp.updated_at DESC"#,
    ).bind(user_id).fetch_all(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?;
    let progress = rows.into_iter().map(|r| ProgressWithChallenge {
        progress: ProgressItem { challenge_id: r.0, selected_option_id: r.1, is_completed: r.2,
            completed_at: r.3, created_at: r.4, updated_at: r.5 },
        challenge_title: Some(r.6), challenge_category_id: Some(r.7),
    }).collect();
    let choices = sqlx::query_as::<_, ChoiceHistoryItem>(
        r#"SELECT client_event_id, challenge_id, selected_option_id, is_correct, device_id,
                  occurred_at, received_at FROM challenge_choice_history
           WHERE user_id = $1 ORDER BY occurred_at DESC, client_event_id DESC"#,
    ).bind(user_id).fetch_all(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?;
    Ok(Json(ProgressV1Response { progress, choices, synced_at: chrono::Utc::now() }))
}

async fn persist_choice(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, user_id: &str, item: &RecordChoiceRequest,
) -> Result<ChoiceResult, ServerError> {
    if item.device_id.trim().is_empty() || item.device_id.len() > 128 {
        return Err(ServerError::BadRequest("Invalid device_id".into()));
    }
    if item.occurred_at > chrono::Utc::now() + chrono::Duration::minutes(5) {
        return Err(ServerError::BadRequest("occurred_at is in the future".into()));
    }
    let is_correct = sqlx::query_scalar::<_, bool>(
        "SELECT is_correct FROM challenge_options WHERE id = $1 AND challenge_id = $2",
    ).bind(item.option_id).bind(item.challenge_id).fetch_optional(&mut **tx).await
        .map_err(|e| ServerError::Internal(e.to_string()))?
        .ok_or_else(|| ServerError::BadRequest("Invalid option or challenge".into()))?;
    let inserted = sqlx::query(
        r#"INSERT INTO challenge_choice_history
           (client_event_id, user_id, challenge_id, selected_option_id, is_correct, device_id, occurred_at)
           VALUES ($1,$2,$3,$4,$5,$6,$7) ON CONFLICT (client_event_id) DO NOTHING"#,
    ).bind(item.client_event_id).bind(user_id).bind(item.challenge_id).bind(item.option_id)
      .bind(is_correct).bind(item.device_id.trim()).bind(item.occurred_at)
      .execute(&mut **tx).await.map_err(|e| ServerError::Internal(e.to_string()))?;
    let status = if inserted.rows_affected() == 0 { "duplicate" } else { "processed" };
    if inserted.rows_affected() > 0 {
        sqlx::query(
            r#"INSERT INTO user_challenge_progress
               (user_id, challenge_id, selected_option_id, is_completed, completed_at, updated_at,
                device_id, offline_created_at, last_synced_at, sync_status)
               VALUES ($1,$2,$3,true,$4,$4,$5,$4,NOW(),'synced')
               ON CONFLICT (user_id, challenge_id) DO UPDATE SET
                 selected_option_id = EXCLUDED.selected_option_id, is_completed = true,
                 completed_at = EXCLUDED.completed_at, updated_at = EXCLUDED.updated_at,
                 device_id = EXCLUDED.device_id, last_synced_at = NOW(), sync_status = 'synced'
               WHERE user_challenge_progress.updated_at <= EXCLUDED.updated_at"#,
        ).bind(user_id).bind(item.challenge_id).bind(item.option_id).bind(item.occurred_at)
          .bind(item.device_id.trim()).execute(&mut **tx).await
          .map_err(|e| ServerError::Internal(e.to_string()))?;
    }
    Ok(ChoiceResult { client_event_id: item.client_event_id, challenge_id: item.challenge_id,
        option_id: item.option_id, is_correct, occurred_at: item.occurred_at, status: status.into() })
}

#[utoipa::path(
    post, path = "/api/v1/progress", request_body = RecordChoiceRequest,
    responses((status = 200, description = "Choice recorded", body = ChoiceResult)),
    security(("bearer_auth" = [])), tag = "progress"
)]
pub async fn record_progress_v1(auth: Auth, State(db): State<Db>, Json(body): Json<RecordChoiceRequest>)
    -> Result<Json<ChoiceResult>, ServerError> {
    let mut tx = db.begin().await.map_err(|e| ServerError::Internal(e.to_string()))?;
    let result = persist_choice(&mut tx, &auth.0.user_id, &body).await?;
    tx.commit().await.map_err(|e| ServerError::Internal(e.to_string()))?;
    Ok(Json(result))
}

#[utoipa::path(
    post, path = "/api/v1/progress/sync", request_body = SyncProgressRequest,
    responses((status = 200, description = "Offline events merged", body = SyncProgressResponse)),
    security(("bearer_auth" = [])), tag = "progress"
)]
pub async fn sync_progress(auth: Auth, State(db): State<Db>, Json(body): Json<SyncProgressRequest>)
    -> Result<Json<SyncProgressResponse>, ServerError> {
    if body.events.len() > 250 { return Err(ServerError::BadRequest("A sync batch may contain at most 250 events".into())); }
    let mut results = Vec::with_capacity(body.events.len());
    let mut processed = 0; let mut duplicate = 0; let mut failed = 0;
    for event in &body.events {
        let mut tx = db.begin().await.map_err(|e| ServerError::Internal(e.to_string()))?;
        match persist_choice(&mut tx, &auth.0.user_id, event).await {
            Ok(result) => {
                if result.status == "duplicate" { duplicate += 1 } else { processed += 1 }
                tx.commit().await.map_err(|e| ServerError::Internal(e.to_string()))?;
                results.push(result);
            }
            Err(_) => { failed += 1; let _ = tx.rollback().await; }
        }
    }
    let synced_at = chrono::Utc::now();
    sqlx::query("INSERT INTO progress_sync_log (user_id, session_id, sync_type, challenges_synced, conflicts_resolved, device_id, failed_count) VALUES ($1,$2,'offline_batch',$3,$4,$5,$6)")
        .bind(&auth.0.user_id).bind(&body.session_id).bind(processed as i32).bind(duplicate as i32)
        .bind(&body.device_id).bind(failed as i32).execute(&db).await
        .map_err(|e| ServerError::Internal(e.to_string()))?;
    Ok(Json(SyncProgressResponse { processed, duplicate, failed, results, synced_at }))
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

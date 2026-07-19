use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct UserChallengeProgress {
    pub id: Uuid,
    pub user_id: String,
    pub challenge_id: Uuid,
    pub is_completed: bool,
    pub selected_option_id: Option<Uuid>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AnonymousProgress {
    pub id: Uuid,
    pub session_id: String,
    pub challenge_id: Uuid,
    pub selected_option_id: Option<Uuid>,
    pub is_completed: bool,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AnonymousProgressRequest {
    pub session_id: String,
    pub challenge_id: Uuid,
    pub option_id: Uuid,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AnonymousProgressResponse {
    pub success: bool,
    pub is_correct: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MigrateProgressRequest {
    pub session_id: String,
    pub anonymous_progress: Vec<MigrateProgressItem>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct MigrateProgressItem {
    pub challenge_id: Uuid,
    pub selected_option_id: Option<Uuid>,
    pub is_completed: bool,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MigrateProgressResponse {
    pub migrated: i32,
    pub conflicts: i32,
    pub failed: i32,
    pub details: Vec<MigrateDetail>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MigrateDetail {
    pub challenge_id: Uuid,
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BeaconSyncRequest {
    #[serde(rename = "type")]
    pub sync_type: String,
    pub items: Vec<BeaconSyncItem>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct BeaconSyncItem {
    pub session_id: String,
    pub challenge_id: Uuid,
    pub selected_option_id: Option<Uuid>,
    pub is_completed: bool,
    pub timestamp: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct BeaconSyncResponse {
    pub success: bool,
    pub processed: i32,
    pub failed: i32,
    pub total: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct RecordChoiceRequest {
    pub client_event_id: Uuid,
    pub challenge_id: Uuid,
    pub option_id: Uuid,
    pub device_id: String,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ChoiceResult {
    pub client_event_id: Uuid,
    pub challenge_id: Uuid,
    pub option_id: Uuid,
    pub is_correct: bool,
    pub occurred_at: DateTime<Utc>,
    pub status: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SyncProgressRequest {
    pub session_id: Option<String>,
    pub device_id: String,
    pub events: Vec<RecordChoiceRequest>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncProgressResponse {
    pub processed: usize,
    pub duplicate: usize,
    pub failed: usize,
    pub results: Vec<ChoiceResult>,
    pub synced_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow, ToSchema)]
pub struct ChoiceHistoryItem {
    pub client_event_id: Uuid,
    pub challenge_id: Uuid,
    pub selected_option_id: Uuid,
    pub is_correct: bool,
    pub device_id: String,
    pub occurred_at: DateTime<Utc>,
    pub received_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProgressV1Response {
    pub progress: Vec<crate::handlers::progress::ProgressWithChallenge>,
    pub choices: Vec<ChoiceHistoryItem>,
    pub synced_at: DateTime<Utc>,
}

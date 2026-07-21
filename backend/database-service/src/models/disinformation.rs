use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDisinformationSimulationRequest {
    pub scenario_id: Uuid,
    pub locale: Option<String>,
    pub post_count: i16,
}

#[derive(Debug, Serialize, sqlx::FromRow, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DisinformationSimulationSession {
    pub id: Uuid,
    pub scenario_id: Uuid,
    pub status: String,
    pub post_count: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecordDisinformationInteractionRequest {
    pub post_id: String,
    pub sequence: i16,
    pub credibility: String,
    pub action: String,
    pub elapsed_ms: i32,
    pub explanation: String,
    #[schema(value_type = Object)]
    pub cues: serde_json::Value,
    #[schema(value_type = Object)]
    pub post_snapshot: serde_json::Value,
}

#[derive(Debug, Serialize, sqlx::FromRow, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DisinformationInteraction {
    pub post_id: String,
    pub sequence: i16,
    pub credibility: String,
    pub action: String,
    pub elapsed_ms: i32,
    pub base_score: i16,
    pub streak: i16,
    pub streak_bonus: i16,
    pub item_score: i16,
    pub amplification_delta: i16,
    pub explanation: String,
    #[schema(value_type = Object)]
    pub cues: serde_json::Value,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DisinformationResult {
    pub session_id: Uuid,
    pub status: String,
    pub overall_score: i16,
    pub detection_accuracy: i16,
    pub longest_streak: i16,
    pub harmful_amplification: i16,
    pub average_reaction_ms: i32,
    pub timing_insight: String,
    pub interactions: Vec<DisinformationInteraction>,
}

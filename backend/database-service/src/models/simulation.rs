use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSimulationRequest {
    pub scenario_id: String,
    pub locale: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow, ToSchema)]
pub struct SimulationSession {
    pub id: Uuid,
    pub user_id: String,
    pub scenario_id: String,
    pub difficulty_level: i16,
    pub emotional_intensity: i16,
    pub competency_score: i16,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CompleteSimulationRequest {
    pub intervention_count: i16,
    pub competency_score: i16,
    pub calibration_report: serde_json::Value,
}

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakeChallengeSet {
    pub challenges: Vec<DeepfakeChallengeItem>,
    pub recommended_difficulty: i32,
    pub confidence_score: Option<i16>,
    pub attempt_count: i64,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakeChallengeItem {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub difficulty: i32,
    pub order_index: i32,
    pub media: DeepfakeMediaDto,
    pub options: Vec<DeepfakeOptionDto>,
    pub indicators: Vec<DeepfakeIndicatorPrompt>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakeMediaDto {
    pub kind: String,
    pub url: String,
    pub mime_type: String,
    pub duration_ms: i32,
    pub time_limit_seconds: i32,
    pub transcript: Option<String>,
    pub captions_url: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakeOptionDto {
    pub id: Uuid,
    pub label: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakeIndicatorPrompt {
    pub id: Uuid,
    pub label: String,
    pub tooltip: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubmitDeepfakeVerdict {
    pub client_attempt_id: Uuid,
    pub challenge_id: Uuid,
    pub option_id: Option<Uuid>,
    #[serde(default)]
    pub selected_indicator_ids: Vec<Uuid>,
    pub elapsed_ms: i32,
    #[serde(default)]
    pub timed_out: bool,
    #[serde(default = "default_locale")]
    pub locale: String,
}

fn default_locale() -> String {
    "en".into()
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakeVerdictResponse {
    pub attempt_id: Uuid,
    pub is_correct: bool,
    pub score: i16,
    pub correct_option_id: Uuid,
    pub confidence_score: i16,
    pub attempt_count: i64,
    pub next_difficulty: i32,
    pub indicator_breakdown: IndicatorBreakdown,
    pub deterministic_summary: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IndicatorBreakdown {
    pub correctly_identified: Vec<IndicatorResult>,
    pub missed: Vec<IndicatorResult>,
    pub false_positives: Vec<IndicatorResult>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IndicatorResult {
    pub id: Uuid,
    pub label: String,
    pub explanation: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakeAttemptContext {
    pub attempt_id: Uuid,
    pub locale: String,
    pub title: String,
    pub selected_verdict: Option<String>,
    pub correct_verdict: String,
    pub is_correct: bool,
    pub timed_out: bool,
    pub creation_method: String,
    pub media_kind: String,
    pub analysis_metadata: serde_json::Value,
    pub confidence_score: i16,
    pub next_difficulty: i32,
    pub indicator_breakdown: IndicatorBreakdown,
}

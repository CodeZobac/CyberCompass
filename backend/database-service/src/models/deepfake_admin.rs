use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeepfakePackRequest {
    pub name: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakePackSummary {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub case_count: i64,
    pub ready_variant_count: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeepfakeCaseRequest {
    pub pack_id: Uuid,
    pub difficulty: i32,
    pub order_index: i32,
    pub media_kind: String,
    pub correct_verdict: String,
    pub creation_method: String,
    pub en: DeepfakeCaseLocale,
    pub pt: DeepfakeCaseLocale,
    pub indicators: Vec<DeepfakeIndicatorInput>,
    pub provenance: DeepfakeProvenanceInput,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DeepfakeCaseLocale {
    pub title: String,
    pub description: String,
    pub transcript: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakeIndicatorInput {
    pub supports_verdict: String,
    pub is_present: bool,
    pub en: DeepfakeIndicatorLocale,
    pub pt: DeepfakeIndicatorLocale,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DeepfakeIndicatorLocale {
    pub label: String,
    pub tooltip: String,
    pub explanation: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeepfakeProvenanceInput {
    pub contributor_alias: String,
    pub consent_date: NaiveDate,
    pub consent_reference: String,
    pub allowed_uses: String,
    pub admin_attested: bool,
    pub source_kind: String,
    pub generation_tool: Option<String>,
    pub generation_model: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreatedDeepfakeCase {
    pub challenge_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateMediaUploadRequest {
    pub challenge_id: Uuid,
    pub locale: String,
    pub original_filename: String,
    pub mime_type: String,
    pub size_bytes: i64,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateMediaUploadResponse {
    pub asset_id: Uuid,
    pub upload_url: String,
    pub content_type: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FinalizeMediaUploadRequest {
    pub asset_id: Uuid,
    pub challenge_id: Uuid,
    pub locale: String,
}

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct AdminUser {
    pub id: Uuid,
    pub user_id: String,
    pub email: String,
    pub is_root_admin: bool,
    pub can_manage_admins: bool,
    pub added_by_admin_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminCheckResponse {
    pub is_admin: bool,
    pub is_root_admin: bool,
    pub can_manage_admins: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AddAdminRequest {
    pub email: String,
    #[serde(rename = "isRootAdmin")]
    pub is_root_admin: Option<bool>,
    #[serde(rename = "canManageAdmins")]
    pub can_manage_admins: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateAdminRequest {
    #[serde(rename = "isRootAdmin")]
    pub is_root_admin: Option<bool>,
    #[serde(rename = "canManageAdmins")]
    pub can_manage_admins: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct PendingChallenge {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub submitted_by_user_id: Option<String>,
    pub submitted_language: Option<String>,
    pub options: serde_json::Value,
    pub assigned_category_id: Option<Uuid>,
    pub status: Option<String>,
    pub reviewed_by_admin_id: Option<Uuid>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub translated_title_en: Option<String>,
    pub translated_title_pt: Option<String>,
    pub translated_description_en: Option<String>,
    pub translated_description_pt: Option<String>,
    pub translated_options: Option<serde_json::Value>,
    pub assigned_difficulty: Option<i32>,
    pub submitted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ApproveQuestionRequest {
    pub translated_title_en: Option<String>,
    pub translated_title_pt: Option<String>,
    pub translated_description_en: Option<String>,
    pub translated_description_pt: Option<String>,
    pub translated_options: Option<serde_json::Value>,
    pub difficulty: Option<i32>,
    pub category_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CategoryRequest {
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct LocalizedChallengeContent {
    pub title: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct LocalizedOptionContent {
    pub en: String,
    pub pt: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct AdminChallengeOptionRequest {
    pub is_correct: bool,
    pub translations: LocalizedOptionContent,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct AdminChallengeRequest {
    pub category_id: Uuid,
    pub difficulty: i32,
    pub order_index: i32,
    #[serde(default)]
    pub is_published: bool,
    pub en: LocalizedChallengeContent,
    pub pt: LocalizedChallengeContent,
    pub options: Vec<AdminChallengeOptionRequest>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AdminOverviewResponse {
    pub pending_questions: i64,
    pub rejected_questions: i64,
    pub draft_challenges: i64,
    pub published_challenges: i64,
    pub categories: i64,
    pub administrators: i64,
}

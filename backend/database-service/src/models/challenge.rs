use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ChallengeCategory {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Challenge {
    pub id: Uuid,
    pub category_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub difficulty: i32,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ChallengeI18n {
    pub id: Uuid,
    pub challenge_id: Uuid,
    pub locale: String,
    pub title: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ChallengeOption {
    pub id: Uuid,
    pub challenge_id: Uuid,
    pub content: String,
    pub is_correct: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ChallengeOptionI18n {
    pub id: Uuid,
    pub option_id: Uuid,
    pub locale: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ChallengeWithI18n {
    #[serde(flatten)]
    pub challenge: Challenge,
    pub localized_title: String,
    pub localized_description: Option<String>,
    pub locale: String,
    pub options: Vec<ChallengeOptionWithI18n>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ChallengeCatalogItem {
    pub id: Uuid,
    pub category_id: Uuid,
    pub localized_title: String,
    pub localized_description: Option<String>,
    pub locale: String,
    pub difficulty: i32,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ChallengeCatalogResponse {
    pub challenges: Vec<ChallengeCatalogItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ChallengeOptionWithI18n {
    #[serde(flatten)]
    pub option: ChallengeOption,
    pub localized_content: String,
    pub locale: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RecordProgressRequest {
    pub challenge_id: Uuid,
    pub option_id: Uuid,
    pub user_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RecordProgressResponse {
    pub is_correct: bool,
    pub correct_option_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SubmitQuestionRequest {
    pub title: String,
    pub description: String,
    pub category: String,
    pub options: Vec<String>,
    pub correct_answer: usize,
    pub language: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SubmitQuestionResponse {
    pub success: bool,
    pub id: Uuid,
    pub message: String,
}

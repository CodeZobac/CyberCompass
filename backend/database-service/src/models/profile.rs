use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UserAchievement {
    pub id: Uuid,
    pub user_id: String,
    pub achievement_type: String,
    pub achievement_name: String,
    pub achievement_description: Option<String>,
    pub earned_at: DateTime<Utc>,
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAchievementRequest {
    pub achievement_type: String,
    pub achievement_name: String,
    pub achievement_description: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProfileShareLink {
    pub id: Uuid,
    pub share_url: String,
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub view_count: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateShareLinkRequest {
    #[serde(rename = "expiresInDays")]
    pub expires_in_days: Option<i32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreateShareLinkResponse {
    #[serde(rename = "shareUrl")]
    pub share_url: String,
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub view_count: i32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ProfileAnalytics {
    pub total_challenges: i32,
    pub completed_challenges: i32,
    pub total_activities: i32,
    pub completed_simulations: i32,
    pub completion_rate: f64,
    pub average_score: f64,
    pub average_learning_score: f64,
    pub ethical_development_score: f64,
    pub category_breakdown: Vec<CategoryBreakdown>,
    pub recent_activity: Vec<RecentActivity>,
    pub achievements: Vec<UserAchievement>,
    pub weak_areas: Vec<WeakArea>,
    pub streak_data: StreakData,
    pub peer_comparison: PeerComparison,
    pub simulation_summaries: Vec<SimulationSummary>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CategoryBreakdown {
    pub category: String,
    pub category_id: Uuid,
    pub completed: i32,
    pub total: i32,
    pub accuracy: f64,
    pub average_difficulty: f64,
    pub simulations_completed: i32,
    pub average_simulation_score: Option<f64>,
    pub latest_simulation_score: Option<f64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RecentActivity {
    pub date: String,
    pub challenges_completed: i32,
    pub simulations_completed: i32,
    pub activities_completed: i32,
    pub score: f64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SimulationSummary {
    pub simulation_type: String,
    pub completed: i32,
    pub average_score: f64,
    pub best_score: f64,
    pub latest_score: f64,
    pub latest_completed_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WeakArea {
    pub category: String,
    pub accuracy: f64,
    pub recommended_challenges: Vec<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct StreakData {
    pub current_streak: i32,
    pub longest_streak: i32,
    pub last_active_date: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PeerComparison {
    pub rank: i32,
    pub percentile: f64,
    pub average_peer_score: f64,
}

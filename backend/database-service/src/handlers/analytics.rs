use std::collections::HashMap;
use uuid::Uuid;

use axum::response::IntoResponse;
use crate::db::Db;
use crate::models::profile::*;
use crate::ServerError;

struct CategoryBuilder {
    name: String,
    id: Uuid,
    slug: String,
    completed: i32,
    total: i32,
    correct: i32,
    answered: i32,
    total_difficulty: f64,
}

struct ProgressRow {
    challenge_id: Uuid,
    selected_option_id: Option<Uuid>,
    is_completed: bool,
    completed_at: Option<chrono::DateTime<chrono::Utc>>,
    difficulty: i32,
    category_id: Uuid,
    category_name: String,
    category_slug: String,
    option_is_correct: bool,
}

struct ChallengeRow {
    difficulty: i32,
    category_id: Uuid,
    category_name: String,
    category_slug: String,
}

pub async fn calculate_analytics(
    user_id: Uuid,
    db: &Db,
) -> Result<axum::response::Response, ServerError> {
    let progress_rows = sqlx::query!(
        r#"SELECT
            ucp.challenge_id,
            ucp.selected_option_id,
            ucp.is_completed,
            ucp.completed_at,
            c.difficulty,
            c.category_id,
            cc.name as category_name,
            cc.slug as category_slug,
            co.is_correct as option_is_correct
           FROM user_challenge_progress ucp
           JOIN challenges c ON c.id = ucp.challenge_id
           JOIN challenge_categories cc ON cc.id = c.category_id
           LEFT JOIN challenge_options co ON co.id = ucp.selected_option_id
           WHERE ucp.user_id = $1"#,
        user_id
    )
    .fetch_all(db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let all_challenges = sqlx::query!(
        r#"SELECT c.difficulty, c.category_id, cc.name as category_name, cc.slug as category_slug
           FROM challenges c
           JOIN challenge_categories cc ON cc.id = c.category_id"#
    )
    .fetch_all(db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let achievement_rows = sqlx::query_as!(
        UserAchievement,
        r#"SELECT id, user_id, achievement_type, achievement_name, achievement_description, earned_at, metadata as "metadata: _", created_at
           FROM user_achievements WHERE user_id = $1 ORDER BY earned_at DESC"#,
        user_id
    )
    .fetch_all(db)
    .await
    .unwrap_or_default();

    let total_challenges = all_challenges.len() as i32;
    let completed_challenges = progress_rows.iter().filter(|p| p.is_completed).count() as i32;
    let completion_rate = if total_challenges > 0 {
        (completed_challenges as f64 / total_challenges as f64) * 100.0
    } else {
        0.0
    };

    let mut category_map: HashMap<Uuid, CategoryBuilder> = HashMap::new();

    for ch in &all_challenges {
        category_map
            .entry(ch.category_id)
            .or_insert_with(|| CategoryBuilder {
                name: ch.category_name.clone(),
                id: ch.category_id,
                slug: ch.category_slug.clone(),
                completed: 0,
                total: 0,
                correct: 0,
                answered: 0,
                total_difficulty: 0.0,
            })
            .total += 1;
        category_map
            .get_mut(&ch.category_id)
            .unwrap()
            .total_difficulty += ch.difficulty as f64;
    }

    for p in &progress_rows {
        if let Some(cat) = category_map.get_mut(&p.category_id) {
            if p.is_completed {
                cat.completed += 1;
            }
            if p.selected_option_id.is_some() {
                cat.answered += 1;
                if p.option_is_correct {
                    cat.correct += 1;
                }
            }
        }
    }

    let category_breakdown: Vec<CategoryBreakdown> = category_map
        .values()
        .map(|c| CategoryBreakdown {
            category: c.name.clone(),
            category_id: c.id,
            completed: c.completed,
            total: c.total,
            accuracy: if c.answered > 0 {
                (c.correct as f64 / c.answered as f64) * 100.0
            } else {
                0.0
            },
            average_difficulty: if c.total > 0 {
                c.total_difficulty / c.total as f64
            } else {
                1.0
            },
        })
        .collect();

    let answered_count = progress_rows.iter().filter(|p| p.selected_option_id.is_some()).count();
    let correct_count = progress_rows
        .iter()
        .filter(|p| p.option_is_correct)
        .count();
    let average_score = if answered_count > 0 {
        (correct_count as f64 / answered_count as f64) * 100.0
    } else {
        0.0
    };

    let ethical_development_score =
        calculate_ethical_score(&category_breakdown, average_score, completion_rate);

    let weak_areas: Vec<WeakArea> = category_breakdown
        .iter()
        .filter(|c| c.accuracy < 70.0 && c.total > 0)
        .map(|c| WeakArea {
            category: c.category.clone(),
            accuracy: c.accuracy,
            recommended_challenges: vec![],
        })
        .collect();

    let streak_data = calculate_streak_data();
    let recent_activity = calculate_recent_activity();

    let peer_comparison = PeerComparison {
        rank: 1,
        percentile: average_score.min(100.0),
        average_peer_score: 65.0,
    };

    let analytics = ProfileAnalytics {
        total_challenges,
        completed_challenges,
        completion_rate,
        average_score,
        ethical_development_score,
        category_breakdown,
        recent_activity,
        achievements: achievement_rows,
        weak_areas,
        streak_data,
        peer_comparison,
    };

    Ok(axum::Json(analytics).into_response())
}

fn calculate_ethical_score(
    category_breakdown: &[CategoryBreakdown],
    average_score: f64,
    completion_rate: f64,
) -> f64 {
    let category_weight = 0.4;
    let accuracy_weight = 0.4;
    let completion_weight = 0.2;

    let category_scores: Vec<f64> = category_breakdown.iter().map(|c| c.accuracy).collect();
    let category_balance = if !category_scores.is_empty() {
        let min = category_scores.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = category_scores.iter().cloned().fold(0.0_f64, f64::max);
        if max > 0.0 { (min / max) * 100.0 } else { 0.0 }
    } else {
        0.0
    };

    let score = category_balance * category_weight
        + average_score * accuracy_weight
        + completion_rate * completion_weight;

    score.min(100.0).round()
}

fn calculate_recent_activity() -> Vec<RecentActivity> {
    use chrono::{Duration, Utc, Datelike};

    let mut days: Vec<RecentActivity> = Vec::new();
    for i in (0..7).rev() {
        let d = Utc::now() - Duration::days(i);
        days.push(RecentActivity {
            date: format!("{}-{:02}-{:02}", d.year(), d.month(), d.day()),
            challenges_completed: 0,
            score: 0.0,
        });
    }

    days
}

fn calculate_streak_data() -> StreakData {
    StreakData {
        current_streak: 0,
        longest_streak: 0,
        last_active_date: String::new(),
    }
}

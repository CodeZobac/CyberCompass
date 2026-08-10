use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use uuid::Uuid;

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

#[derive(sqlx::FromRow)]
struct AnalyticsProgressRow {
    selected_option_id: Option<Uuid>,
    is_completed: bool,
    completed_at: Option<DateTime<Utc>>,
    category_id: Uuid,
    option_is_correct: bool,
}

#[derive(Default)]
struct ActivityDay {
    challenges: i32,
    simulations: i32,
    scores: Vec<f64>,
}

pub async fn calculate_analytics(user_id: &str, db: &Db) -> Result<ProfileAnalytics, ServerError> {
    let progress_rows = sqlx::query_as::<_, AnalyticsProgressRow>(
        r#"SELECT
            ucp.selected_option_id,
            ucp.is_completed,
            ucp.completed_at,
            c.category_id,
            COALESCE(co.is_correct, FALSE) as option_is_correct
           FROM user_challenge_progress ucp
           JOIN challenges c ON c.id = ucp.challenge_id
           LEFT JOIN challenge_options co ON co.id = ucp.selected_option_id
           WHERE ucp.user_id = $1"#,
    )
    .bind(user_id)
    .fetch_all(db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;

    let all_challenges = sqlx::query!(
        r#"SELECT c.difficulty, c.category_id, cc.name as category_name, cc.slug as category_slug
           FROM challenges c
           JOIN challenge_categories cc ON cc.id = c.category_id"#
    )
    .fetch_all(db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;

    let simulations = sqlx::query_as::<_, (String, i16, DateTime<Utc>)>(
        r#"SELECT simulation_type, competency_score, COALESCE(completed_at, updated_at)
           FROM simulation_sessions
           WHERE user_id=$1 AND status='completed'
           ORDER BY COALESCE(completed_at, updated_at) DESC"#,
    )
    .bind(user_id)
    .fetch_all(db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;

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
    let completed_challenges = progress_rows.iter().filter(|progress| progress.is_completed).count() as i32;
    let completed_simulations = simulations.len() as i32;
    let total_activities = completed_challenges + completed_simulations;
    let completion_rate = if total_challenges > 0 {
        completed_challenges as f64 / total_challenges as f64 * 100.0
    } else {
        0.0
    };

    let mut category_map: HashMap<Uuid, CategoryBuilder> = HashMap::new();
    for challenge in &all_challenges {
        let category = category_map.entry(challenge.category_id).or_insert_with(|| CategoryBuilder {
            name: challenge.category_name.clone(),
            id: challenge.category_id,
            slug: challenge.category_slug.clone(),
            completed: 0,
            total: 0,
            correct: 0,
            answered: 0,
            total_difficulty: 0.0,
        });
        category.total += 1;
        category.total_difficulty += challenge.difficulty as f64;
    }

    for progress in &progress_rows {
        if let Some(category) = category_map.get_mut(&progress.category_id) {
            if progress.is_completed {
                category.completed += 1;
            }
            if progress.selected_option_id.is_some() {
                category.answered += 1;
                if progress.option_is_correct {
                    category.correct += 1;
                }
            }
        }
    }

    let mut simulations_by_type: HashMap<String, Vec<(i16, DateTime<Utc>)>> = HashMap::new();
    for (simulation_type, score, completed_at) in &simulations {
        simulations_by_type.entry(simulation_type.clone()).or_default().push((*score, *completed_at));
    }

    let mut category_breakdown: Vec<CategoryBreakdown> = category_map.values().map(|category| {
        let category_simulations = simulations_by_type.get(&category.slug);
        CategoryBreakdown {
            category: category.name.clone(),
            category_id: category.id,
            completed: category.completed,
            total: category.total,
            accuracy: percentage(category.correct, category.answered),
            average_difficulty: if category.total > 0 { category.total_difficulty / category.total as f64 } else { 1.0 },
            simulations_completed: category_simulations.map_or(0, |items| items.len() as i32),
            average_simulation_score: category_simulations.map(|items| average(items.iter().map(|item| item.0 as f64))),
            latest_simulation_score: category_simulations.and_then(|items| items.first()).map(|item| item.0 as f64),
        }
    }).collect();
    category_breakdown.sort_by(|left, right| left.category.cmp(&right.category));

    let answered_count = progress_rows.iter().filter(|progress| progress.selected_option_id.is_some()).count() as i32;
    let correct_count = progress_rows.iter().filter(|progress| progress.selected_option_id.is_some() && progress.option_is_correct).count() as i32;
    let average_score = percentage(correct_count, answered_count);

    let quiz_activity_scores = progress_rows.iter()
        .filter(|progress| progress.is_completed && progress.selected_option_id.is_some())
        .map(|progress| if progress.option_is_correct { 100.0 } else { 0.0 });
    let simulation_activity_scores = simulations.iter().map(|simulation| simulation.1 as f64);
    let average_learning_score = average(quiz_activity_scores.chain(simulation_activity_scores));

    let mut activity_days: BTreeMap<NaiveDate, ActivityDay> = BTreeMap::new();
    for progress in &progress_rows {
        if !progress.is_completed { continue; }
        if let Some(completed_at) = progress.completed_at {
            let day = activity_days.entry(completed_at.date_naive()).or_default();
            day.challenges += 1;
            if progress.selected_option_id.is_some() {
                day.scores.push(if progress.option_is_correct { 100.0 } else { 0.0 });
            }
        }
    }
    for (_, score, completed_at) in &simulations {
        let day = activity_days.entry(completed_at.date_naive()).or_default();
        day.simulations += 1;
        day.scores.push(*score as f64);
    }

    let active_dates: Vec<NaiveDate> = activity_days.keys().copied().collect();
    let streak_data = calculate_streak_data(&active_dates, Utc::now().date_naive());
    let recent_activity = calculate_recent_activity(&activity_days, Utc::now().date_naive());

    let simulation_summaries = build_simulation_summaries(&simulations_by_type);
    let ethical_development_score = calculate_learning_score(&category_breakdown, average_learning_score, completion_rate);
    let weak_areas = category_breakdown.iter().filter(|category| category.accuracy < 70.0 && category.total > 0)
        .map(|category| WeakArea { category: category.category.clone(), accuracy: category.accuracy, recommended_challenges: vec![] })
        .collect();

    Ok(ProfileAnalytics {
        total_challenges,
        completed_challenges,
        total_activities,
        completed_simulations,
        completion_rate,
        average_score,
        average_learning_score,
        ethical_development_score,
        category_breakdown,
        recent_activity,
        achievements: achievement_rows,
        weak_areas,
        streak_data,
        peer_comparison: PeerComparison { rank: 1, percentile: average_learning_score.min(100.0), average_peer_score: 65.0 },
        simulation_summaries,
    })
}

fn percentage(part: i32, total: i32) -> f64 {
    if total > 0 { part as f64 / total as f64 * 100.0 } else { 0.0 }
}

fn average(values: impl Iterator<Item = f64>) -> f64 {
    let values: Vec<f64> = values.collect();
    if values.is_empty() { 0.0 } else { values.iter().sum::<f64>() / values.len() as f64 }
}

fn build_simulation_summaries(groups: &HashMap<String, Vec<(i16, DateTime<Utc>)>>) -> Vec<SimulationSummary> {
    let mut summaries: Vec<_> = groups.iter().map(|(simulation_type, items)| SimulationSummary {
        simulation_type: simulation_type.clone(),
        completed: items.len() as i32,
        average_score: average(items.iter().map(|item| item.0 as f64)),
        best_score: items.iter().map(|item| item.0 as f64).fold(0.0, f64::max),
        latest_score: items.first().map_or(0.0, |item| item.0 as f64),
        latest_completed_at: items.first().map_or_else(String::new, |item| item.1.to_rfc3339()),
    }).collect();
    summaries.sort_by(|left, right| left.simulation_type.cmp(&right.simulation_type));
    summaries
}

fn calculate_recent_activity(days: &BTreeMap<NaiveDate, ActivityDay>, today: NaiveDate) -> Vec<RecentActivity> {
    (0..7).map(|offset| {
        let date = today - Duration::days(offset);
        let activity = days.get(&date);
        let challenges = activity.map_or(0, |item| item.challenges);
        let simulations = activity.map_or(0, |item| item.simulations);
        RecentActivity {
            date: date.to_string(),
            challenges_completed: challenges,
            simulations_completed: simulations,
            activities_completed: challenges + simulations,
            score: activity.map_or(0.0, |item| average(item.scores.iter().copied())),
        }
    }).collect()
}

fn calculate_streak_data(dates: &[NaiveDate], today: NaiveDate) -> StreakData {
    let unique: HashSet<NaiveDate> = dates.iter().copied().collect();
    let mut ordered: Vec<_> = unique.iter().copied().collect();
    ordered.sort_unstable();
    let mut longest = 0;
    let mut run = 0;
    let mut previous: Option<NaiveDate> = None;
    for date in &ordered {
        run = if previous.is_some_and(|prior| *date == prior + Duration::days(1)) { run + 1 } else { 1 };
        longest = longest.max(run);
        previous = Some(*date);
    }
    let last = ordered.last().copied();
    let mut current = 0;
    if last.is_some_and(|date| date == today || date == today - Duration::days(1)) {
        let mut cursor = last.unwrap();
        while unique.contains(&cursor) {
            current += 1;
            cursor -= Duration::days(1);
        }
    }
    StreakData {
        current_streak: current,
        longest_streak: longest,
        last_active_date: last.map_or_else(String::new, |date| date.to_string()),
    }
}

fn calculate_learning_score(categories: &[CategoryBreakdown], average_score: f64, completion_rate: f64) -> f64 {
    let scores: Vec<f64> = categories.iter().filter(|category| category.accuracy > 0.0).map(|category| category.accuracy).collect();
    let balance = if scores.is_empty() { 0.0 } else {
        let min = scores.iter().copied().fold(f64::INFINITY, f64::min);
        let max = scores.iter().copied().fold(0.0, f64::max);
        if max > 0.0 { min / max * 100.0 } else { 0.0 }
    };
    (balance * 0.4 + average_score * 0.4 + completion_rate * 0.2).min(100.0).round()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_current_and_longest_streaks() {
        let today = NaiveDate::from_ymd_opt(2026, 7, 20).unwrap();
        let dates = vec![today - Duration::days(4), today - Duration::days(3), today - Duration::days(1), today];
        let streak = calculate_streak_data(&dates, today);
        assert_eq!(streak.current_streak, 2);
        assert_eq!(streak.longest_streak, 2);
        assert_eq!(streak.last_active_date, "2026-07-20");
    }

    #[test]
    fn stale_activity_has_no_current_streak() {
        let today = NaiveDate::from_ymd_opt(2026, 7, 20).unwrap();
        let streak = calculate_streak_data(&[today - Duration::days(3)], today);
        assert_eq!(streak.current_streak, 0);
        assert_eq!(streak.longest_streak, 1);
    }

    #[test]
    fn each_activity_has_equal_score_weight() {
        assert_eq!(average([100.0, 0.0, 80.0].into_iter()), 60.0);
    }
}

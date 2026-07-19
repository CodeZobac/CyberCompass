use axum::{extract::{Path, State}, http::StatusCode, Json};
use uuid::Uuid;

use crate::{crypto, db::Db, error::ServerError, middleware::Auth, models::simulation::{CompleteSimulationRequest, CreateSimulationRequest, ResumableSimulation, SaveSimulationStateRequest, SimulationSession}};

/// Create an adaptive cyberbullying simulation session.
#[utoipa::path(
    post,
    path = "/api/v1/simulations",
    request_body = CreateSimulationRequest,
    responses((status = 201, description = "Simulation created", body = SimulationSession)),
    security(("bearer_auth" = [])),
    tag = "simulations"
)]
pub async fn create_simulation(
    State(db): State<Db>,
    Auth(user): Auth,
    Json(request): Json<CreateSimulationRequest>,
) -> Result<(StatusCode, Json<SimulationSession>), ServerError> {
    if !matches!(request.scenario_id.as_str(), "social_media" | "gaming" | "messaging") {
        return Err(ServerError::BadRequest("Unknown simulation scenario".into()));
    }
    let _locale = request.locale.as_deref().unwrap_or("en");
    let session = sqlx::query_as::<_, SimulationSession>(
        r#"INSERT INTO simulation_sessions (id, user_id, scenario_id)
           VALUES ($1, $2, $3)
           RETURNING id, user_id, scenario_id, difficulty_level, emotional_intensity,
                     competency_score, status, created_at, updated_at"#,
    )
    .bind(Uuid::new_v4())
    .bind(user.user_id)
    .bind(request.scenario_id)
    .fetch_one(&db)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    Ok((StatusCode::CREATED, Json(session)))
}

#[utoipa::path(
    put,
    path = "/api/v1/simulations/{id}/complete",
    params(("id" = Uuid, Path, description = "Simulation ID")),
    request_body = CompleteSimulationRequest,
    responses((status = 200, description = "Simulation completed", body = SimulationSession)),
    security(("bearer_auth" = [])),
    tag = "simulations"
)]
pub async fn complete_simulation(
    State(db): State<Db>,
    Auth(user): Auth,
    Path(id): Path<Uuid>,
    Json(request): Json<CompleteSimulationRequest>,
) -> Result<Json<SimulationSession>, ServerError> {
    if !(0..=6).contains(&request.intervention_count) || !(0..=100).contains(&request.competency_score) {
        return Err(ServerError::BadRequest("Invalid simulation completion metrics".into()));
    }
    let report = serde_json::to_vec(&request.calibration_report)
        .map_err(|_| ServerError::BadRequest("Invalid calibration report".into()))?;
    if report.len() > 128 * 1024 { return Err(ServerError::BadRequest("Calibration report is too large".into())); }
    let (encrypted_report, key_version) = crypto::encrypt(&report)?;
    let session = sqlx::query_as::<_, SimulationSession>(
        r#"UPDATE simulation_sessions SET status = 'completed', intervention_count = $1,
           competency_score = $2, calibration_report = '{"encrypted":true}'::jsonb,
           encrypted_state = $3, encryption_key_version = $4, updated_at = NOW()
           WHERE id = $5 AND user_id = $6 AND status = 'active'
           RETURNING id, user_id, scenario_id, difficulty_level, emotional_intensity,
                     competency_score, status, created_at, updated_at"#,
    ).bind(request.intervention_count).bind(request.competency_score)
      .bind(encrypted_report).bind(key_version).bind(id).bind(user.user_id)
      .fetch_optional(&db).await.map_err(|error| ServerError::Internal(error.to_string()))?
      .ok_or_else(|| ServerError::NotFound("Active simulation not found".into()))?;
    Ok(Json(session))
}

#[utoipa::path(
    put, path = "/api/v1/simulations/{id}/state",
    params(("id" = Uuid, Path, description = "Simulation ID")),
    request_body = SaveSimulationStateRequest,
    responses((status = 204, description = "State persisted")),
    security(("bearer_auth" = [])), tag = "simulations"
)]
pub async fn save_simulation_state(
    State(db): State<Db>, Auth(user): Auth, Path(id): Path<Uuid>, Json(request): Json<SaveSimulationStateRequest>,
) -> Result<StatusCode, ServerError> {
    if !(0..=100).contains(&request.turn) || !(1..=5).contains(&request.difficulty) || !(0..=100).contains(&request.intensity) {
        return Err(ServerError::BadRequest("Invalid simulation state".into()));
    }
    let plaintext = serde_json::to_vec(&request.sensitive_state)
        .map_err(|_| ServerError::BadRequest("Invalid sensitive state".into()))?;
    if plaintext.len() > 256 * 1024 { return Err(ServerError::BadRequest("Simulation state is too large".into())); }
    let (encrypted, key_version) = crypto::encrypt(&plaintext)?;
    let result = sqlx::query(
        r#"UPDATE simulation_sessions SET turn_number=$1, difficulty_level=$2, emotional_intensity=$3,
           active_role=$4, paused=$5, safety_pause=$6, encrypted_state=$7, encryption_key_version=$8,
           state_updated_at=NOW(), updated_at=NOW() WHERE id=$9 AND user_id=$10 AND status='active'"#,
    ).bind(request.turn).bind(request.difficulty).bind(request.intensity).bind(request.active_role)
      .bind(request.paused).bind(request.safety_pause).bind(encrypted).bind(key_version).bind(id)
      .bind(user.user_id).execute(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?;
    if result.rows_affected() == 0 { return Err(ServerError::NotFound("Active simulation not found".into())); }
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get, path = "/api/v1/simulations/active",
    responses((status = 200, description = "Most recent resumable simulation", body = ResumableSimulation),
              (status = 204, description = "No active simulation")),
    security(("bearer_auth" = [])), tag = "simulations"
)]
pub async fn get_active_simulation(
    State(db): State<Db>, Auth(user): Auth,
) -> Result<impl axum::response::IntoResponse, ServerError> {
    type Row = (Uuid, String, i16, i16, i16, Option<String>, bool, Option<serde_json::Value>, Option<String>, chrono::DateTime<chrono::Utc>);
    let row = sqlx::query_as::<_, Row>(
        r#"SELECT id, scenario_id, turn_number, difficulty_level, emotional_intensity, active_role,
                  paused, safety_pause, encrypted_state, updated_at FROM simulation_sessions
           WHERE user_id=$1 AND status='active' AND encrypted_state IS NOT NULL
           ORDER BY updated_at DESC LIMIT 1"#,
    ).bind(user.user_id).fetch_optional(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?;
    let Some(row) = row else { return Ok((StatusCode::NO_CONTENT, Json(None::<ResumableSimulation>))); };
    let plaintext = crypto::decrypt(row.8.as_deref().ok_or_else(|| ServerError::Internal("Missing simulation state".into()))?)?;
    let sensitive_state = serde_json::from_slice(&plaintext).map_err(|_| ServerError::Internal("Invalid stored simulation state".into()))?;
    Ok((StatusCode::OK, Json(Some(ResumableSimulation { id: row.0, scenario_id: row.1, turn: row.2,
        difficulty: row.3, intensity: row.4, active_role: row.5, paused: row.6, safety_pause: row.7,
        sensitive_state, updated_at: row.9 }))))
}

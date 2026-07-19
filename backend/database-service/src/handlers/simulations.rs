use axum::{extract::{Path, State}, http::StatusCode, Json};
use uuid::Uuid;

use crate::{db::Db, error::ServerError, middleware::Auth, models::simulation::{CompleteSimulationRequest, CreateSimulationRequest, SimulationSession}};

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
    let session = sqlx::query_as::<_, SimulationSession>(
        r#"UPDATE simulation_sessions SET status = 'completed', intervention_count = $1,
           competency_score = $2, calibration_report = $3, updated_at = NOW()
           WHERE id = $4 AND user_id = $5 AND status = 'active'
           RETURNING id, user_id, scenario_id, difficulty_level, emotional_intensity,
                     competency_score, status, created_at, updated_at"#,
    ).bind(request.intervention_count).bind(request.competency_score)
      .bind(request.calibration_report).bind(id).bind(user.user_id)
      .fetch_optional(&db).await.map_err(|error| ServerError::Internal(error.to_string()))?
      .ok_or_else(|| ServerError::NotFound("Active simulation not found".into()))?;
    Ok(Json(session))
}

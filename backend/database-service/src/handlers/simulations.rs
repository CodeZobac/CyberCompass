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
    let locale = request.locale.as_deref().unwrap_or("en");
    if !matches!(locale, "en" | "pt") {
        return Err(ServerError::BadRequest("Unsupported locale".into()));
    }
    let mut transaction = db.begin().await.map_err(|error| ServerError::Internal(error.to_string()))?;
    sqlx::query(
        "UPDATE simulation_sessions SET status='abandoned', updated_at=NOW() WHERE user_id=$1 AND simulation_type='cyberbullying' AND status='active'",
    )
    .bind(&user.user_id)
    .execute(&mut *transaction)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    let session = sqlx::query_as::<_, SimulationSession>(
        r#"INSERT INTO simulation_sessions (id, user_id, scenario_id, simulation_type, simulation_locale)
           VALUES ($1, $2, $3, 'cyberbullying', $4)
           RETURNING id, user_id, scenario_id, difficulty_level, emotional_intensity,
                     competency_score, status, created_at, updated_at"#,
    )
    .bind(Uuid::new_v4())
    .bind(&user.user_id)
    .bind(request.scenario_id)
    .bind(locale)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|error| ServerError::Internal(error.to_string()))?;
    transaction.commit().await.map_err(|error| ServerError::Internal(error.to_string()))?;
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
    let existing = sqlx::query_as::<_, SimulationSession>(
        r#"SELECT id, user_id, scenario_id, difficulty_level, emotional_intensity,
                  competency_score, status, created_at, updated_at
           FROM simulation_sessions WHERE id=$1 AND user_id=$2"#,
    ).bind(id).bind(&user.user_id).fetch_optional(&db).await
      .map_err(|error| ServerError::Internal(error.to_string()))?
      .ok_or_else(|| ServerError::NotFound("Simulation not found".into()))?;
    if existing.status == "completed" {
        return Ok(Json(existing));
    }
    if existing.status != "active" {
        return Err(ServerError::NotFound("Active simulation not found".into()));
    }
    let report = serde_json::to_vec(&request.calibration_report)
        .map_err(|_| ServerError::BadRequest("Invalid calibration report".into()))?;
    if report.len() > 128 * 1024 { return Err(ServerError::BadRequest("Calibration report is too large".into())); }
    let (encrypted_report, key_version, report_stored) = match crypto::encrypt(&report) {
        Ok((encrypted, version)) => (Some(encrypted), Some(version), true),
        Err(error) => {
            tracing::warn!("Calibration detail was not stored because encryption is unavailable: {:?}", error);
            (None, None, false)
        }
    };
    let mut transaction = db.begin().await.map_err(|error| ServerError::Internal(error.to_string()))?;
    let session = sqlx::query_as::<_, SimulationSession>(
        r#"UPDATE simulation_sessions SET status = 'completed', intervention_count = $1,
           competency_score = $2, calibration_report = jsonb_build_object('encrypted',$5::boolean,'stored',$5::boolean),
           encrypted_state = $3, encryption_key_version = $4, completed_at = NOW(),
           result_report = jsonb_build_object('overallScore', $2, 'interventionCount', $1), updated_at = NOW()
           WHERE id = $6 AND user_id = $7 AND status = 'active'
           RETURNING id, user_id, scenario_id, difficulty_level, emotional_intensity,
                     competency_score, status, created_at, updated_at"#,
    ).bind(request.intervention_count).bind(request.competency_score)
      .bind(encrypted_report).bind(key_version).bind(report_stored).bind(id).bind(&user.user_id)
      .fetch_optional(&mut *transaction).await.map_err(|error| ServerError::Internal(error.to_string()))?
      .ok_or_else(|| ServerError::NotFound("Active simulation not found".into()))?;
    sqlx::query(
        r#"INSERT INTO user_achievements (user_id,achievement_type,achievement_name,achievement_description,metadata)
           VALUES ($1,'milestone','first_simulation','Completed a first simulation','{"key":"first_simulation","source":"simulation"}'::jsonb)
           ON CONFLICT (user_id,achievement_type,achievement_name) DO NOTHING"#,
    ).bind(&user.user_id).execute(&mut *transaction).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    if request.competency_score >= 80 {
        sqlx::query(
            r#"INSERT INTO user_achievements (user_id,achievement_type,achievement_name,achievement_description,metadata)
               VALUES ($1,'milestone','strong_simulation_score','Scored 80 or higher in a simulation','{"key":"strong_simulation_score","source":"simulation"}'::jsonb)
               ON CONFLICT (user_id,achievement_type,achievement_name) DO NOTHING"#,
        ).bind(&user.user_id).execute(&mut *transaction).await.map_err(|error| ServerError::Internal(error.to_string()))?;
    }
    transaction.commit().await.map_err(|error| ServerError::Internal(error.to_string()))?;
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
    type Row = (Uuid, String, String, i16, i16, i16, Option<String>, bool, Option<serde_json::Value>, Option<String>, chrono::DateTime<chrono::Utc>);
    let row = sqlx::query_as::<_, Row>(
        r#"SELECT id, scenario_id, simulation_locale, turn_number, difficulty_level, emotional_intensity, active_role,
                  paused, safety_pause, encrypted_state, updated_at FROM simulation_sessions
           WHERE user_id=$1 AND status='active' AND encrypted_state IS NOT NULL
           ORDER BY updated_at DESC LIMIT 1"#,
    ).bind(user.user_id).fetch_optional(&db).await.map_err(|e| ServerError::Internal(e.to_string()))?;
    let Some(row) = row else { return Ok((StatusCode::NO_CONTENT, Json(None::<ResumableSimulation>))); };
    let plaintext = crypto::decrypt(row.9.as_deref().ok_or_else(|| ServerError::Internal("Missing simulation state".into()))?)?;
    let sensitive_state = serde_json::from_slice(&plaintext).map_err(|_| ServerError::Internal("Invalid stored simulation state".into()))?;
    Ok((StatusCode::OK, Json(Some(ResumableSimulation { id: row.0, scenario_id: row.1, locale: row.2, turn: row.3,
        difficulty: row.4, intensity: row.5, active_role: row.6, paused: row.7, safety_pause: row.8,
        sensitive_state, updated_at: row.10 }))))
}

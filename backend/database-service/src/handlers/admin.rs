use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::db::Db;
use crate::middleware::Auth;
use crate::models::admin::*;
use crate::ServerError;

#[derive(Debug, Deserialize)]
pub struct QuestionsQuery {
    pub status: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/admin/check",
    responses(
        (status = 200, description = "Admin check result", body = AdminCheckResponse),
        (status = 401, description = "Unauthorized"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn check_admin(
    auth: Auth,
    State(db): State<Db>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let admin = sqlx::query_as!(
        AdminUser,
        r#"SELECT id, user_id, email, is_root_admin, can_manage_admins, added_by_admin_id, created_at
           FROM admin_users WHERE user_id = $1"#,
        user_id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    match admin {
        Some(a) => Ok(Json(AdminCheckResponse {
            is_admin: true,
            is_root_admin: a.is_root_admin,
            can_manage_admins: a.can_manage_admins,
        })),
        None => Ok(Json(AdminCheckResponse {
            is_admin: false,
            is_root_admin: false,
            can_manage_admins: false,
        })),
    }
}

#[utoipa::path(
    get,
    path = "/api/admin/users",
    responses(
        (status = 200, description = "List of admins"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_admins(
    auth: Auth,
    State(db): State<Db>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = auth.0.user_id.clone();

    let permissions = check_permissions(&user_id, &db).await?;
    if !permissions.has_permission {
        return Err(ServerError::Forbidden("No permission to manage admins".into()));
    }

    let admins = sqlx::query_as!(
        AdminUser,
        r#"SELECT id, user_id, email, is_root_admin, can_manage_admins, added_by_admin_id, created_at
           FROM admin_users ORDER BY created_at DESC"#
    )
    .fetch_all(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({ "admins": admins })))
}

#[utoipa::path(
    post,
    path = "/api/admin/users",
    request_body = AddAdminRequest,
    responses(
        (status = 200, description = "Admin added"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "User not found"),
        (status = 409, description = "User is already an admin"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn add_admin(
    auth: Auth,
    State(db): State<Db>,
    Json(body): Json<AddAdminRequest>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = auth.0.user_id.clone();

    let permissions = check_permissions(&user_id, &db).await?;
    if !permissions.has_permission {
        return Err(ServerError::Forbidden("No permission to manage admins".into()));
    }

    if !permissions.is_root_admin && (body.is_root_admin.unwrap_or(false) || body.can_manage_admins.unwrap_or(false)) {
        return Err(ServerError::Forbidden(
            "Only root admins can grant administrative privileges".into(),
        ));
    }

    let email_regex = regex::Regex::new(r"^[^\s@]+@[^\s@]+\.[^\s@]+$").unwrap();
    if !email_regex.is_match(&body.email) {
        return Err(ServerError::BadRequest("Invalid email format".into()));
    }

    let existing_user = sqlx::query_scalar!(
        r#"SELECT id FROM users WHERE email = $1"#,
        body.email
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?
    .ok_or(ServerError::NotFound("User with this email not found".into()))?;

    let existing_admin = sqlx::query_scalar!(
        r#"SELECT id FROM admin_users WHERE user_id = $1"#,
        existing_user
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    if existing_admin.is_some() {
        return Err(ServerError::Conflict("User is already an admin".into()));
    }

    let current_admin_id = sqlx::query_scalar!(
        r#"SELECT id FROM admin_users WHERE user_id = $1"#,
        user_id
    )
    .fetch_one(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let new_admin = sqlx::query_as!(
        AdminUser,
        r#"INSERT INTO admin_users (user_id, email, is_root_admin, can_manage_admins, added_by_admin_id)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, user_id, email, is_root_admin, can_manage_admins, added_by_admin_id, created_at"#,
        existing_user,
        body.email,
        body.is_root_admin.unwrap_or(false),
        body.can_manage_admins.unwrap_or(false),
        current_admin_id
    )
    .fetch_one(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "message": "Admin added successfully",
        "admin": new_admin
    })))
}

#[utoipa::path(
    get,
    path = "/api/admin/questions",
    params(
        ("status" = Option<String>, Query, description = "Filter by status, default pending"),
    ),
    responses(
        (status = 200, description = "List of pending questions"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn list_questions(
    auth: Auth,
    State(db): State<Db>,
    Query(params): Query<QuestionsQuery>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let is_admin = sqlx::query_scalar!(
        r#"SELECT id FROM admin_users WHERE user_id = $1"#,
        user_id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    if is_admin.is_none() {
        return Err(ServerError::Forbidden("Access denied".into()));
    }

    let status = params.status.as_deref().unwrap_or("pending");

    let questions = sqlx::query!(
        r#"SELECT pc.id, pc.title, pc.description, pc.submitted_by_user_id, pc.submitted_language, pc.options,
                  pc.assigned_category_id, pc.status, pc.reviewed_by_admin_id, pc.reviewed_at,
                  pc.translated_title_en, pc.translated_title_pt, pc.translated_description_en, pc.translated_description_pt,
                  pc.translated_options, pc.assigned_difficulty, pc.submitted_at,
                  u.name as submitter_name, u.email as submitter_email,
                  cc.name as category_name, cc.slug as category_slug
           FROM pending_challenges pc
           LEFT JOIN users u ON u.id = pc.submitted_by_user_id
           LEFT JOIN challenge_categories cc ON cc.id = pc.assigned_category_id
           WHERE pc.status = $1 ORDER BY pc.submitted_at DESC"#,
        status
    )
    .fetch_all(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let questions_json: Vec<serde_json::Value> = questions
        .into_iter()
        .map(|q| {
            serde_json::json!({
                "id": q.id,
                "title": q.title,
                "description": q.description,
                "submitted_by_user_id": q.submitted_by_user_id,
                "submitted_by_user": {
                    "name": q.submitter_name,
                    "email": q.submitter_email,
                },
                "submitted_language": q.submitted_language,
                "options": q.options,
                "assigned_category_id": q.assigned_category_id,
                "assigned_category": {
                    "name": q.category_name,
                    "slug": q.category_slug,
                },
                "status": q.status,
                "reviewed_by_admin_id": q.reviewed_by_admin_id,
                "reviewed_at": q.reviewed_at,
                "translated_title_en": q.translated_title_en,
                "translated_title_pt": q.translated_title_pt,
                "translated_description_en": q.translated_description_en,
                "translated_description_pt": q.translated_description_pt,
                "translated_options": q.translated_options,
                "assigned_difficulty": q.assigned_difficulty,
                "submitted_at": q.submitted_at,
            })
        })
        .collect();

    Ok(Json(serde_json::json!({ "questions": questions_json })))
}

#[utoipa::path(
    post,
    path = "/api/admin/questions/{id}/approve",
    request_body = ApproveQuestionRequest,
    params(
        ("id" = Uuid, Path, description = "Pending question ID"),
    ),
    responses(
        (status = 200, description = "Question approved"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Question not found"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn approve_question(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
    Json(body): Json<ApproveQuestionRequest>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = &auth.0.user_id;

    let admin_id = sqlx::query_scalar!(
        r#"SELECT id FROM admin_users WHERE user_id = $1"#,
        user_id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?
    .ok_or(ServerError::Forbidden("Access denied".into()))?;

    let pending = sqlx::query_as!(
        PendingChallenge,
        r#"SELECT id, title, description, submitted_by_user_id, submitted_language, options as "options: _",
                  assigned_category_id, status as "status: _", reviewed_by_admin_id, reviewed_at,
                  translated_title_en, translated_title_pt, translated_description_en, translated_description_pt,
                  translated_options as "translated_options: _", assigned_difficulty, submitted_at
           FROM pending_challenges WHERE id = $1 AND status = 'pending'"#,
        id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?
    .ok_or(ServerError::NotFound("Question not found".into()))?;

    let submitted_lang = pending.submitted_language.as_deref().unwrap_or("en");
    let category_id = body.category_id.or(pending.assigned_category_id);
    let difficulty = body.difficulty.unwrap_or(1);

    let title_en = if submitted_lang == "en" {
        pending.title.clone()
    } else {
        body.translated_title_en.clone().unwrap_or(pending.title.clone())
    };
    let desc_en = if submitted_lang == "en" {
        pending.description.clone()
    } else {
        body.translated_description_en.clone().or(pending.description.clone())
    };

    let challenge_id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO challenges (category_id, title, description, difficulty, order_index)
           VALUES ($1, $2, $3, $4, 0) RETURNING id"#,
        category_id,
        title_en,
        desc_en,
        difficulty
    )
    .fetch_one(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let title_pt = if submitted_lang == "pt" {
        pending.title.clone()
    } else {
        body.translated_title_pt.clone().unwrap_or_default()
    };
    let desc_pt = if submitted_lang == "pt" {
        pending.description.clone()
    } else {
        body.translated_description_pt.clone()
    };

    sqlx::query!(
        r#"INSERT INTO challenges_i18n (challenge_id, locale, title, description) VALUES
           ($1, 'en', $2, $3),
           ($1, 'pt', $4, $5)"#,
        challenge_id,
        title_en,
        desc_en,
        title_pt,
        desc_pt
    )
    .execute(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    let options = pending.options.as_array().map_or(&[][..], |v| v.as_slice());
    for opt in options {
        let content = opt["content"].as_str().unwrap_or("");
        let is_correct = opt["is_correct"].as_bool().unwrap_or(false);

        let option_id: Uuid = sqlx::query_scalar!(
            r#"INSERT INTO challenge_options (challenge_id, content, is_correct) VALUES ($1, $2, $3) RETURNING id"#,
            challenge_id,
            content,
            is_correct
        )
        .fetch_one(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?;

        sqlx::query!(
            r#"INSERT INTO challenge_options_i18n (option_id, locale, content) VALUES
               ($1, 'en', $2),
               ($1, 'pt', $2)"#,
            option_id,
            content
        )
        .execute(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?;
    }

    sqlx::query!(
        r#"UPDATE pending_challenges SET
           status = 'approved',
           reviewed_by_admin_id = $1,
           reviewed_at = NOW(),
           translated_title_en = $2,
           translated_title_pt = $3,
           translated_description_en = $4,
           translated_description_pt = $5,
           translated_options = $6,
           assigned_difficulty = $7
           WHERE id = $8"#,
        admin_id,
        body.translated_title_en,
        body.translated_title_pt,
        body.translated_description_en,
        body.translated_description_pt,
        body.translated_options,
        body.difficulty,
        id
    )
    .execute(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "challengeId": challenge_id,
        "message": "Question approved and challenge created successfully"
    })))
}

#[utoipa::path(
    put,
    path = "/api/admin/users/{id}",
    request_body = UpdateAdminRequest,
    params(
        ("id" = Uuid, Path, description = "Admin user ID"),
    ),
    responses(
        (status = 200, description = "Admin updated"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Admin not found"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn update_admin(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateAdminRequest>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = auth.0.user_id.clone();

    let permissions = check_permissions(&user_id, &db).await?;
    if !permissions.has_permission {
        return Err(ServerError::Forbidden("No permission to manage admins".into()));
    }

    if !permissions.is_root_admin
        && (body.is_root_admin.unwrap_or(false) || body.can_manage_admins.unwrap_or(false))
    {
        return Err(ServerError::Forbidden(
            "Only root admins can grant elevated privileges".into(),
        ));
    }

    let updated = sqlx::query_as!(
        AdminUser,
        r#"UPDATE admin_users SET
           is_root_admin = COALESCE($1, is_root_admin),
           can_manage_admins = COALESCE($2, can_manage_admins)
           WHERE id = $3
           RETURNING id, user_id, email, is_root_admin, can_manage_admins, added_by_admin_id, created_at"#,
        body.is_root_admin,
        body.can_manage_admins,
        id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?
    .ok_or(ServerError::NotFound("Admin not found".into()))?;

    Ok(Json(serde_json::json!({
        "message": "Admin updated successfully",
        "admin": updated
    })))
}

#[utoipa::path(
    delete,
    path = "/api/admin/users/{id}",
    params(
        ("id" = Uuid, Path, description = "Admin user ID"),
    ),
    responses(
        (status = 200, description = "Admin removed"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden"),
        (status = 404, description = "Admin not found"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn delete_admin(
    auth: Auth,
    State(db): State<Db>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ServerError> {
    let user_id = auth.0.user_id.clone();

    let permissions = check_permissions(&user_id, &db).await?;
    if !permissions.has_permission {
        return Err(ServerError::Forbidden("No permission to manage admins".into()));
    }

    let admin = sqlx::query_as!(
        AdminUser,
        r#"SELECT id, user_id, email, is_root_admin, can_manage_admins, added_by_admin_id, created_at
           FROM admin_users WHERE id = $1"#,
        id
    )
    .fetch_optional(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    if admin.is_none() {
        return Err(ServerError::NotFound("Admin not found".into()));
    }

    if admin.as_ref().map(|a| a.is_root_admin).unwrap_or(false)
        && !permissions.is_root_admin
    {
        return Err(ServerError::Forbidden(
            "Only root admins can remove root admins".into(),
        ));
    }

    sqlx::query!(
        r#"DELETE FROM admin_users WHERE id = $1"#,
        id
    )
    .execute(&db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "Admin removed successfully"
    })))
}

struct AdminPermissions {
    has_permission: bool,
    is_root_admin: bool,
}

async fn check_permissions(
    user_id: &str,
    db: &Db,
) -> Result<AdminPermissions, ServerError> {
    let admin = sqlx::query_as!(
        AdminUser,
        r#"SELECT id, user_id, email, is_root_admin, can_manage_admins, added_by_admin_id, created_at
           FROM admin_users WHERE user_id = $1"#,
        user_id
    )
    .fetch_optional(db)
    .await
    .map_err(|e| ServerError::Internal(e.to_string()))?;

    match admin {
        Some(a) => Ok(AdminPermissions {
            has_permission: a.is_root_admin || a.can_manage_admins,
            is_root_admin: a.is_root_admin,
        }),
        None => Ok(AdminPermissions {
            has_permission: false,
            is_root_admin: false,
        }),
    }
}

use axum::{
    extract::{Path, State},
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::db::Db;
use crate::middleware::Auth;
use crate::models::admin::*;
use crate::ServerError;

#[utoipa::path(
    get,
    path = "/api/v1/admin/check",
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
    path = "/api/v1/admin/users",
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
    path = "/api/v1/admin/users",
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
    put,
    path = "/api/v1/admin/users/{id}",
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

    if body.is_root_admin.is_some() && !permissions.is_root_admin {
        return Err(ServerError::Forbidden(
            "Only root admins can change root administrator status".into(),
        ));
    }

    if !permissions.is_root_admin
        && (body.is_root_admin.unwrap_or(false) || body.can_manage_admins.unwrap_or(false))
    {
        return Err(ServerError::Forbidden(
            "Only root admins can grant elevated privileges".into(),
        ));
    }

    if body.is_root_admin == Some(false) {
        let target_is_root = sqlx::query_scalar::<_, bool>(
            "SELECT is_root_admin FROM admin_users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?
        .ok_or(ServerError::NotFound("Admin not found".into()))?;
        let root_count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM admin_users WHERE is_root_admin = true",
        )
        .fetch_one(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?;
        if target_is_root && root_count <= 1 {
            return Err(ServerError::Conflict(
                "The final root administrator cannot be demoted".into(),
            ));
        }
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
    path = "/api/v1/admin/users/{id}",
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

    if admin.as_ref().map(|a| a.is_root_admin).unwrap_or(false) {
        let root_count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM admin_users WHERE is_root_admin = true",
        )
        .fetch_one(&db)
        .await
        .map_err(|e| ServerError::Internal(e.to_string()))?;
        if root_count <= 1 {
            return Err(ServerError::Conflict(
                "The final root administrator cannot be removed".into(),
            ));
        }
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

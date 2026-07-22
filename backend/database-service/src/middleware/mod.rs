use axum::{
    async_trait,
    extract::{FromRequestParts, Request, State},
    http::request::Parts,
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::Deserialize;

use crate::db::Db;
use crate::models::user::Claims;
use crate::ServerError;

#[derive(Debug, Clone, Deserialize)]
pub struct AuthUser {
    pub user_id: String,
    pub email: Option<String>,
    pub name: Option<String>,
    pub role: String,
}

impl AuthUser {
    pub fn from_claims(claims: &Claims) -> Self {
        Self {
            user_id: claims.sub.clone(),
            email: claims.email.clone(),
            name: claims.name.clone(),
            role: claims.role.clone().unwrap_or_else(|| "user".into()),
        }
    }
}

/// Applied to every administrative route after JWT authentication. Database
/// membership is checked again by handlers so role removals take effect immediately.
pub async fn admin_role_middleware(req: Request, next: Next) -> Result<Response, ServerError> {
    let is_admin = req
        .extensions()
        .get::<AuthUser>()
        .map(|user| user.role == "admin")
        .unwrap_or(false);

    if !is_admin {
        return Err(ServerError::Forbidden("Administrator role required".into()));
    }

    Ok(next.run(req).await)
}

#[derive(Debug, Clone)]
pub struct Auth(pub AuthUser);

#[async_trait]
impl<S: Send + Sync> FromRequestParts<S> for Auth {
    type Rejection = ServerError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_user = parts
            .extensions
            .get::<AuthUser>()
            .cloned()
            .ok_or(ServerError::Unauthorized)?;

        Ok(Auth(auth_user))
    }
}

pub async fn auth_middleware(
    State(db): State<Db>,
    mut req: Request,
    next: Next,
) -> Result<Response, ServerError> {
    let secret = std::env::var("JWT_SECRET")
        .map_err(|_| ServerError::Internal("JWT_SECRET is not configured".into()))?;
    let issuer = std::env::var("JWT_ISSUER").unwrap_or_else(|_| "cybercompass-web".into());
    let audience = std::env::var("JWT_AUDIENCE").unwrap_or_else(|_| "cybercompass-api".into());

    let auth_header = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));

    let token: String = match auth_header {
        Some(t) => t.to_string(),
        None => {
            let cookie = req
                .headers()
                .get("cookie")
                .and_then(|v| v.to_str().ok())
                .and_then(|cookies| {
                    cookies.split(';').find_map(|c| {
                        let mut parts = c.trim().splitn(2, '=');
                        let name = parts.next()?.trim();
                        let value = parts.next()?.trim();
                        if name == "next-auth.session-token" {
                            Some(value.to_string())
                        } else {
                            None
                        }
                    })
                });
            match cookie {
                Some(t) => t,
                None => return Err(ServerError::Unauthorized),
            }
        }
    };

    let decoding_key = DecodingKey::from_secret(secret.as_bytes());
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[issuer]);
    validation.set_audience(&[audience]);

    let token_data = decode::<Claims>(&token, &decoding_key, &validation)
        .map_err(|_| ServerError::Unauthorized)?;

    let auth_user = AuthUser::from_claims(&token_data.claims);

    // Auto-upsert: ensure a user row exists for this authenticated identity.
    // This replaces the old NextAuth/Supabase adapter that created users on login.
    // We use ON CONFLICT to handle both insert (first login) and update (subsequent logins).
    if let Err(e) = sqlx::query!(
        r#"INSERT INTO users (id, name, email, created_at, updated_at)
           VALUES ($1, $2, $3, NOW(), NOW())
           ON CONFLICT (id) DO UPDATE SET
             email = COALESCE(EXCLUDED.email, users.email),
             name = COALESCE(EXCLUDED.name, users.name),
             updated_at = NOW()"#,
        auth_user.user_id,
        auth_user.name,
        auth_user.email,
    )
    .execute(&db)
    .await
    {
        tracing::error!("Failed to upsert user {}: {}", auth_user.user_id, e);
    }

    req.extensions_mut().insert(auth_user);

    Ok(next.run(req).await)
}

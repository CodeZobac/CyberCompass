use axum::{
    async_trait,
    extract::{FromRequestParts, Request},
    http::request::Parts,
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use serde::Deserialize;

use crate::models::user::Claims;
use crate::ServerError;

#[derive(Debug, Clone, Deserialize)]
pub struct AuthUser {
    pub user_id: String,
    pub email: Option<String>,
}

impl AuthUser {
    pub fn from_claims(claims: &Claims) -> Self {
        Self {
            user_id: claims.sub.clone(),
            email: claims.email.clone(),
        }
    }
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
    mut req: Request,
    next: Next,
) -> Result<Response, ServerError> {
    let secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "change-me-in-production".into());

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
                    cookies
                        .split(';')
                        .find_map(|c| {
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
    let validation = Validation::new(Algorithm::HS256);

    let token_data = decode::<Claims>(&token, &decoding_key, &validation)
        .map_err(|_| ServerError::Unauthorized)?;

    let auth_user = AuthUser::from_claims(&token_data.claims);
    req.extensions_mut().insert(auth_user);

    Ok(next.run(req).await)
}

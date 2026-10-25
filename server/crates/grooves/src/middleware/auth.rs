use axum::extract::{Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::Response;
use grooves_model::User;
use sqlx::SqlitePool;
use tracing::warn;

use crate::AppState;
use crate::error::{GroovesError, GroovesResult};
use crate::util::hash_session_token;

pub async fn auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> GroovesResult<Response> {
    let auth_token = bearer_token(req.headers())?;

    let user = get_user_from_auth_token(&state.db_pool, auth_token)
        .await
        .map_err(GroovesError::InternalError)?
        .ok_or(GroovesError::Unauthorized)?;

    tracing::Span::current().record("user_id", user.id);

    req.extensions_mut().insert(user);
    Ok(next.run(req).await)
}

pub fn bearer_token(headers: &HeaderMap) -> GroovesResult<&str> {
    let auth_header = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok());

    let Some(auth_header) = auth_header else {
        warn!("missing authorization header");
        return Err(GroovesError::Unauthorized);
    };

    let Some(auth_token) = auth_header.strip_prefix("Bearer ") else {
        warn!("invalid authorization header format");
        return Err(GroovesError::Unauthorized);
    };

    Ok(auth_token)
}

pub async fn get_user_from_auth_token(
    db_pool: &SqlitePool,
    token: &str,
) -> anyhow::Result<Option<User>> {
    let user: Option<User> = sqlx::query_as(r#"SELECT users.* FROM sessions JOIN users ON sessions.user_id = users.id WHERE sessions.token_hash=?"#)
        .bind(hash_session_token(token))
        .fetch_optional(db_pool)
        .await?;

    Ok(user)
}

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;
use grooves_model::User;
use tracing::warn;

use crate::AppState;
use crate::error::{GroovesError, GroovesResult};

pub async fn auth(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> GroovesResult<Response> {
    let auth_header = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|header| header.to_str().ok());

    let Some(auth_header) = auth_header else {
        warn!("missing authorization header");
        return Err(GroovesError::Unauthorized);
    };

    if !auth_header.starts_with("Bearer ") {
        warn!("invalid authorization header format");
        return Err(GroovesError::Unauthorized);
    }

    let auth_token = &auth_header[7..];

    let user = get_user_from_auth_token(state, auth_token)
        .await
        .map_err(GroovesError::InternalError)?
        .ok_or(GroovesError::Unauthorized)?;

    tracing::Span::current().record("user_id", user.id);

    req.extensions_mut().insert(user);
    Ok(next.run(req).await)
}

pub async fn get_user_from_auth_token(
    state: AppState,
    token: &str,
) -> anyhow::Result<Option<User>> {
    let user: Option<User> = sqlx::query_as(r#"SELECT "user".* FROM session JOIN "user" ON session.user_id = "user".id WHERE session.token=$1"#)
        .bind(token)
        .fetch_optional(&state.db_pool)
        .await?;

    Ok(user)
}

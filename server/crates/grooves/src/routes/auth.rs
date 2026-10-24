use anyhow::{Context, anyhow};
use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use grooves_model::User;
use rspotify::model::SubscriptionLevel;
use rspotify::prelude::{BaseClient, Id, OAuthClient};
use tracing::trace;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::api::auth::{LoginRequest, LoginResponse};
use crate::error::{GroovesError, GroovesResult};
use crate::middleware::auth::bearer_token;
use crate::util::{generate_session_token, hash_session_token};

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(login, logout))
}

/// Log in with a Spotify authorization code
///
/// Exchanges the code for a Spotify token and creates a new session. The user
/// must have Spotify Premium.
#[utoipa::path(
    post,
    path = "/",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Logged in", body = LoginResponse),
        (status = 500, description = "Internal server error", body = String),
    ),
)]
async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> GroovesResult<Json<LoginResponse>> {
    let client = state.spotify.unauthenticated();

    trace!("requesting token");
    if let Err(err) = client.request_token(&payload.code).await {
        match err {
            rspotify::ClientError::Http(http_err) => match *http_err {
                rspotify::http::HttpError::StatusCode(response) => {
                    let status = response.status();
                    let body = response.text().await.unwrap_or_default();
                    tracing::error!(%status, %body, "spotify rejected token request");
                }
                other => tracing::error!(error = ?other, "spotify token request failed"),
            },
            other => tracing::error!(error = ?other, "spotify token request failed"),
        }
        return Err(GroovesError::InternalError(anyhow!(
            "failed to request token"
        )));
    }

    trace!("getting current user");
    let user = client.current_user().await.context("failed to get user")?;

    // TODO: This should be a different error
    if !matches!(user.product, Some(SubscriptionLevel::Premium)) {
        return Err(GroovesError::InternalError(anyhow!("Must be premium user")));
    }

    let existing_user: Option<User> = sqlx::query_as(r#"SELECT * FROM users WHERE spotify_id=?"#)
        .bind(user.id.id())
        .fetch_optional(&state.db_pool)
        .await?;

    let token = {
        let token = client.get_token();
        let token = token.lock().await.unwrap();
        token.clone()
    };

    let user: User = if let Some(user) = existing_user {
        sqlx::query_as(r#"UPDATE users SET token=? WHERE id=? RETURNING *"#)
            .bind(sqlx::types::Json::from(token))
            .bind(user.id)
            .fetch_one(&state.db_pool)
            .await?
    } else {
        sqlx::query_as(r#"INSERT INTO users (spotify_id, token) VALUES (?, ?) RETURNING *"#)
            .bind(user.id.id())
            .bind(sqlx::types::Json::from(token))
            .fetch_one(&state.db_pool)
            .await?
    };

    tracing::Span::current().record("user_id", user.id);

    let session_token = generate_session_token();

    tracing::info!("created session");

    sqlx::query(r#"INSERT INTO sessions (user_id, token_hash) VALUES (?, ?)"#)
        .bind(user.id)
        .bind(hash_session_token(&session_token))
        .execute(&state.db_pool)
        .await?;

    Ok(Json(LoginResponse {
        token: session_token,
    }))
}

/// Log out
#[utoipa::path(
    delete,
    path = "/",
    tag = "auth",
    responses(
        (status = 200, description = "Logged out"),
        (status = 401, description = "Missing session token"),
    ),
    security(("bearer" = [])),
)]
async fn logout(State(state): State<AppState>, headers: HeaderMap) -> GroovesResult<()> {
    let auth_token = bearer_token(&headers)?;

    sqlx::query(r#"DELETE FROM sessions WHERE token_hash=?"#)
        .bind(hash_session_token(auth_token))
        .execute(&state.db_pool)
        .await?;

    Ok(())
}

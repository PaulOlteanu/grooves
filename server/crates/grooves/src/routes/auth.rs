use anyhow::{Context, anyhow};
use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum_macros::debug_handler;
use grooves_model::User;
use rspotify::prelude::{BaseClient, Id, OAuthClient};
use tracing::{info, trace};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::api::auth::{LoginRequest, LoginResponse};
use crate::api::error::ErrorResponse;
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
        (status = 400, description = "Invalid authorization code", body = ErrorResponse),
        (status = 403, description = "The user doesn't have Spotify Premium", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
)]
#[debug_handler]
#[tracing::instrument(skip_all, fields(user_id = tracing::field::Empty))]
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

                    // Spotify responds with a 400 for invalid or expired codes
                    if status.is_client_error() {
                        return Err(GroovesError::InvalidRequest(
                            "invalid authorization code".to_owned(),
                        ));
                    }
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

    let token = {
        let token = client.get_token();
        let token = token.lock().await.unwrap();
        token.clone().map(grooves_model::Token::from)
    };

    let user: User = sqlx::query_as(
        r#"INSERT INTO users (spotify_id, token) VALUES (?, ?)
           ON CONFLICT(spotify_id) DO UPDATE SET token=excluded.token
           RETURNING *"#,
    )
    .bind(user.id.id())
    .bind(sqlx::types::Json::from(token))
    .fetch_one(&state.db_pool)
    .await?;

    tracing::Span::current().record("user_id", user.id);

    let session_token = generate_session_token();

    sqlx::query(r#"INSERT INTO sessions (user_id, token_hash) VALUES (?, ?)"#)
        .bind(user.id)
        .bind(hash_session_token(&session_token))
        .execute(&state.db_pool)
        .await?;

    info!("logged in, created session");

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
        (status = 204, description = "Logged out"),
        (status = 401, description = "Missing session token", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    security(("bearer" = [])),
)]
#[debug_handler]
#[tracing::instrument(skip_all)]
async fn logout(State(state): State<AppState>, headers: HeaderMap) -> GroovesResult<StatusCode> {
    let auth_token = bearer_token(&headers)?;

    sqlx::query(r#"DELETE FROM sessions WHERE token_hash=?"#)
        .bind(hash_session_token(auth_token))
        .execute(&state.db_pool)
        .await?;

    info!("logged out");

    Ok(StatusCode::NO_CONTENT)
}

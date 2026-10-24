use anyhow::{Context, anyhow};
use axum::Json;
use axum::extract::State;
use grooves_model::{Session, User};
use rspotify::model::SubscriptionLevel;
use rspotify::prelude::{BaseClient, Id, OAuthClient};
use tracing::trace;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::api::auth::{LoginRequest, LoginResponse};
use crate::error::{GroovesError, GroovesResult};
use crate::util::generate_session_token;
use crate::util::spotify::init_client;

pub fn router() -> OpenApiRouter<AppState> {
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
    let mut client = init_client();
    client.oauth.redirect_uri = format!("{}/callback", std::env::var("FRONTEND_URL").unwrap());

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

    let existing_user: Option<User> = sqlx::query_as(r#"SELECT * FROM "user" WHERE spotify_id=$1"#)
        .bind(user.id.id())
        .fetch_optional(&state.db_pool)
        .await?;

    let token = {
        let token = client.get_token();
        let token = token.lock().await.unwrap();
        token.clone()
    };

    let user: User = if let Some(user) = existing_user {
        sqlx::query_as(r#"UPDATE "user" SET token=$1 WHERE id=$2 RETURNING *"#)
            .bind(sqlx::types::Json::from(token))
            .bind(user.id)
            .fetch_one(&state.db_pool)
            .await?
    } else {
        sqlx::query_as(r#"INSERT INTO "user" (spotify_id, token) VALUES ($1, $2) RETURNING *"#)
            .bind(user.id.id())
            .bind(sqlx::types::Json::from(token))
            .fetch_one(&state.db_pool)
            .await?
    };

    tracing::Span::current().record("user_id", user.id);

    let session_token = generate_session_token();

    tracing::info!("created session");

    let session: Session =
        sqlx::query_as(r#"INSERT INTO session (user_id, token) VALUES ($1, $2) RETURNING *"#)
            .bind(user.id)
            .bind(session_token)
            .fetch_one(&state.db_pool)
            .await?;

    Ok(Json(LoginResponse {
        token: session.token,
    }))
}

/// Log out (not yet implemented)
#[utoipa::path(
    delete,
    path = "/",
    tag = "auth",
    responses((status = 200, description = "Logged out", body = String)),
)]
// TODO: This
async fn logout() -> &'static str {
    "TODO"
}

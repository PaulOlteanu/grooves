use std::time::Duration;

use anyhow::anyhow;
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::Response;
use axum::{Extension, Json};
use axum_macros::debug_handler;
use futures_util::StreamExt;
use grooves_model::{Playlist, User};
use grooves_player::connector::MakeSpotifyConnector;
use grooves_player::controller::Command as ControllerCommand;
use tokio::time::timeout;
use tracing::{info, warn};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::AppState;
use crate::api::error::ErrorResponse;
use crate::api::player::{PlaybackInfo, PlayerCommand};
use crate::error::{GroovesError, GroovesResult};
use crate::middleware::auth::get_user_from_auth_token;

const AUTH_TIMEOUT: Duration = Duration::from_secs(10);

pub fn authed_routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(command_handler))
}

/// The websocket authenticates over the socket itself
pub fn public_routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(ws_handler))
}

/// Subscribe to playback updates
///
/// Upgrades to a websocket. The client must send its session token as the
/// first text message within 10 seconds, otherwise the connection is closed.
/// The server then sends a JSON `PlaybackInfo` message (or `null` when nothing
/// is playing) whenever playback changes.
#[utoipa::path(
    get,
    path = "/",
    tag = "player",
    responses((status = 101, description = "Switching to the websocket protocol")),
)]
#[debug_handler]
#[tracing::instrument(skip_all)]
async fn ws_handler(State(state): State<AppState>, ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(move |websocket| handle_websocket(state, websocket))
}

async fn wait_for_auth(state: &AppState, websocket: &mut WebSocket) -> Option<User> {
    loop {
        match websocket.recv().await {
            Some(Ok(Message::Text(token))) => {
                return get_user_from_auth_token(&state.db_pool, &token)
                    .await
                    .ok()
                    .flatten();
            }

            // These are handled by the library
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}

            _ => return None,
        }
    }
}

#[tracing::instrument(
    name = "ws_connection",
    skip(state, websocket),
    fields(connection_id = %Uuid::new_v4(), user_id = tracing::field::Empty)
)]
async fn handle_websocket(state: AppState, mut websocket: WebSocket) {
    // TODO: There should be a general idle timeout on the websocket connection
    let Ok(Some(mut user)) = timeout(AUTH_TIMEOUT, wait_for_auth(&state, &mut websocket)).await
    else {
        return;
    };

    tracing::Span::current().record("user_id", user.id);
    info!("websocket authenticated");

    let Some(spotify_token) = user.token.take() else {
        return;
    };

    let make_connector = MakeSpotifyConnector::new(state.spotify.clone(), spotify_token.into());
    let controller_handle = state
        .controller_registry
        .get_or_create_controller(user.id, make_connector);

    let mut playback_stream = controller_handle.playback_stream();

    loop {
        let playback_item = tokio::select! {
            playback_item = playback_stream.next() => {
                playback_item
            }

            // The client never actually sends anything, we just need to poll it to
            // respond to possible websocket ping/pongs, and so that if it closes
            // we can react.
            message = websocket.recv() => {
                let Some(Ok(_)) = message else {
                    break;
                };

                continue;
            }
        };

        let Some(playback_item) = playback_item else {
            break;
        };

        let playback_item = playback_item.map(PlaybackInfo::from);
        let message = match serde_json::to_string(&playback_item) {
            Ok(m) => m,
            Err(error) => {
                warn!(%error, "failed to encode playback event");
                break;
            }
        };

        if let Err(error) = websocket.send(Message::Text(message.into())).await {
            warn!(%error, "failed to send playback event on websocket");
            break;
        }
    }

    info!("websocket closing");
}

/// Send a command to the player
#[utoipa::path(
    post,
    path = "/command",
    tag = "player",
    request_body = PlayerCommand,
    responses(
        (status = 202, description = "Command sent to the player"),
        (status = 400, description = "Playlist has no albums, or album index is out of range", body = ErrorResponse),
        (status = 401, description = "Missing or invalid session token", body = ErrorResponse),
        (status = 404, description = "Playlist not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    security(("bearer" = [])),
)]
#[debug_handler]
#[tracing::instrument(skip_all, fields(command = ?command))]
pub async fn command_handler(
    State(state): State<AppState>,
    Extension(mut current_user): Extension<User>,
    Json(command): Json<PlayerCommand>,
) -> GroovesResult<StatusCode> {
    let registry = &state.controller_registry;

    let player_command = match command {
        PlayerCommand::Play {
            playlist_id,
            album_index,
            song_index,
        } => {
            let playlist: Playlist =
                sqlx::query_as("SELECT * FROM playlists WHERE id = ? AND user_id = ?")
                    .bind(playlist_id)
                    .bind(current_user.id)
                    .fetch_optional(&state.db_pool)
                    .await?
                    .ok_or(GroovesError::NotFound)?;

            if playlist.albums.is_empty() {
                return Err(GroovesError::InvalidRequest(
                    "playlist has no albums".to_owned(),
                ));
            }

            if album_index.is_some_and(|index| index >= playlist.albums.len()) {
                return Err(GroovesError::InvalidRequest(
                    "album index out of range".to_owned(),
                ));
            }

            ControllerCommand::Play {
                playlist,
                album_index,
                song_index,
            }
        }
        PlayerCommand::NextAlbum => ControllerCommand::NextAlbum,
        PlayerCommand::PrevAlbum => ControllerCommand::PrevAlbum,
    };

    let Some(spotify_token) = current_user.token.take() else {
        return Err(GroovesError::Unauthorized);
    };
    let make_connector = MakeSpotifyConnector::new(state.spotify.clone(), spotify_token.into());
    let controller_handle = registry.get_or_create_controller(current_user.id, make_connector);

    match controller_handle.send_command(player_command) {
        Ok(_) => {
            info!("sent command to player");

            Ok(StatusCode::ACCEPTED)
        }
        Err(error) => {
            warn!(%error, "failed to send command to controller");

            Err(GroovesError::InternalError(anyhow!("command failed")))
        }
    }
}

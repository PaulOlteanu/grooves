use std::time::Duration;

use anyhow::anyhow;
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{State, WebSocketUpgrade};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use axum_macros::debug_handler;
use futures_util::StreamExt;
use grooves_model::{Playlist, User};
use grooves_player::connector::MakeSpotifyConnector;
use grooves_player::controller::Command as PlayerCommand;
use serde::{Deserialize, Serialize};
use tokio::time::timeout;
use tracing::{info, warn};
use uuid::Uuid;

use crate::error::{GroovesError, GroovesResult};
use crate::middleware::auth::get_user_from_auth_token;
use crate::{AppState, middleware};

const AUTH_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    Play {
        playlist_id: i32,
        album_index: Option<usize>,
        song_index: Option<usize>,
    },
    NextAlbum,
    PrevAlbum,
}

pub fn router(state: AppState) -> Router<AppState> {
    Router::new().route("/", get(ws_handler)).route(
        "/command",
        post(command_handler).route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            middleware::auth::auth,
        )),
    )
}

async fn ws_handler(State(state): State<AppState>, ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(move |websocket| handle_websocket(state, websocket))
}

async fn wait_for_auth(state: &AppState, websocket: &mut WebSocket) -> Option<User> {
    loop {
        match websocket.recv().await {
            Some(Ok(Message::Text(token))) => {
                return get_user_from_auth_token(state.clone(), &token)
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

    let Some(spotify_token) = user.token.take() else {
        return;
    };

    let make_connector = MakeSpotifyConnector::new(spotify_token);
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

#[debug_handler]
pub async fn command_handler(
    State(state): State<AppState>,
    Extension(mut current_user): Extension<User>,
    Json(command): Json<Command>,
) -> GroovesResult<impl IntoResponse> {
    let registry = &state.controller_registry;

    let player_command = match command {
        Command::Play {
            playlist_id,
            album_index,
            song_index,
        } => {
            let playlist: Playlist =
                sqlx::query_as("SELECT * FROM playlist WHERE id = $1 AND owner_id = $2")
                    .bind(playlist_id)
                    .bind(current_user.id)
                    .fetch_optional(&state.db_pool)
                    .await?
                    .ok_or(GroovesError::NotFound)?;

            if playlist.albums.is_empty() {
                return Err(GroovesError::InvalidRequest);
            }

            PlayerCommand::Play {
                playlist,
                album_index,
                song_index,
            }
        }
        Command::NextAlbum => PlayerCommand::NextAlbum,
        Command::PrevAlbum => PlayerCommand::PrevAlbum,
    };

    let Some(spotify_token) = current_user.token.take() else {
        return Err(GroovesError::Unauthorized);
    };
    let make_connector = MakeSpotifyConnector::new(spotify_token);
    let controller_handle = registry.get_or_create_controller(current_user.id, make_connector);

    match controller_handle.send_command(player_command) {
        Ok(_) => Ok("sent command"),
        Err(error) => {
            warn!(%error, "failed to send command to controller");

            Err(GroovesError::InternalError(anyhow!("command failed")))
        }
    }
}

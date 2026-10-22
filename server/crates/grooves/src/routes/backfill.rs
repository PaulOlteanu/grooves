use std::sync::Arc;
use std::time::Duration;

use anyhow::anyhow;
use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use axum_macros::debug_handler;
use grooves_model::{Playlist, User};
use rspotify::prelude::BaseClient;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::AppState;
use crate::error::{GroovesError, GroovesResult};
use crate::util::spotify;

pub fn router(_state: AppState) -> Router<AppState> {
    Router::new().route("/{playlist_id}", post(backfill_playlist))
}

#[derive(Debug, Serialize, Deserialize)]
struct BackfillRequest {
    session_token: String,
}

#[debug_handler]
async fn backfill_playlist(
    State(state): State<AppState>,
    Path(playlist_id): Path<i32>,
    Json(payload): Json<BackfillRequest>,
) -> GroovesResult<impl IntoResponse> {
    let user = get_user(Arc::clone(&state), &payload.session_token)
        .await
        .map_err(GroovesError::InternalError)?
        .ok_or(GroovesError::Unauthorized)?;
    let token = user.token.ok_or(GroovesError::Unauthorized)?;
    let client = spotify::client_with_token(token);

    let playlist: Option<Playlist> = sqlx::query_as(r#"SELECT * FROM playlist WHERE id = $1"#)
        .bind(playlist_id)
        .fetch_optional(&state.db_pool)
        .await?;

    let Some(playlist) = playlist else {
        return Ok("playlist not found");
    };

    let mut updated_playlist = playlist.clone();

    for (i, album) in playlist.albums.into_iter().enumerate() {
        info!("backfilling {}", album.name);

        let track = client
            .track(album.songs[0].spotify_id.clone(), None)
            .await?;
        tokio::time::sleep(Duration::from_secs(2)).await;

        let Some(album_id) = track.album.id else {
            return Err(GroovesError::InternalError(anyhow!("album had no id")));
        };

        let result = client.album(album_id, None).await?;
        tokio::time::sleep(Duration::from_secs(2)).await;

        updated_playlist.albums[i].spotify_id = result.id;
        let original_songs = result
            .tracks
            .items
            .into_iter()
            .filter_map(|t| t.id)
            .collect();

        updated_playlist.albums[i].original_songs = original_songs;
    }

    let _playlist: Playlist = sqlx::query_as(
        r#"UPDATE playlist
            SET albums = $1
            WHERE id = $2
            RETURNING *"#,
    )
    .bind(sqlx::types::Json::from(updated_playlist.albums.clone()))
    .bind(playlist_id)
    .fetch_optional(&state.db_pool)
    .await?
    .ok_or(GroovesError::NotFound)?;

    Ok("backfilled successfully")
}

pub async fn get_user(state: AppState, token: &str) -> anyhow::Result<Option<User>> {
    let user: Option<User> = sqlx::query_as(r#"SELECT "user".* FROM session JOIN "user" ON session.user_id = "user".id WHERE session.token=$1"#)
        .bind(token)
        .fetch_optional(&state.db_pool)
        .await?;

    Ok(user)
}

use std::sync::Arc;
use std::time::Duration;

use anyhow::anyhow;
use axum::Json;
use axum::extract::{Path, State};
use axum_macros::debug_handler;
use grooves_model::{Playlist, User};
use rspotify::prelude::BaseClient;
use tracing::info;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::api::backfill::BackfillRequest;
use crate::error::{GroovesError, GroovesResult};
use crate::util::spotify;

pub fn router(_state: AppState) -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(backfill_playlist))
}

/// Backfill album metadata for a playlist
///
/// Fetches each album's Spotify ID and full tracklist from Spotify. Requests
/// are rate limited, so this can take a while for large playlists.
#[utoipa::path(
    post,
    path = "/{playlist_id}",
    tag = "backfill",
    params(("playlist_id" = i32, Path)),
    request_body = BackfillRequest,
    responses(
        (status = 200, description = "Playlist backfilled", body = String),
        (status = 401, description = "Invalid session token"),
        (status = 404, description = "Playlist not found"),
        (status = 500, description = "Internal server error", body = String),
    ),
)]
#[debug_handler]
async fn backfill_playlist(
    State(state): State<AppState>,
    Path(playlist_id): Path<i32>,
    Json(payload): Json<BackfillRequest>,
) -> GroovesResult<&'static str> {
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
        return Err(GroovesError::NotFound);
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

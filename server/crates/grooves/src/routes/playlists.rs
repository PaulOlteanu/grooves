use std::collections::HashSet;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use axum_macros::debug_handler;
use grooves_model::User;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::api::playlist::{Playlist, PlaylistRequest, PlaylistSummary};
use crate::error::{GroovesError, GroovesResult};

pub fn authed_routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_playlists, create_playlist))
        .routes(routes!(get_playlist, update_playlist, delete_playlist))
}

fn into_model_albums(albums: Vec<crate::api::playlist::Album>) -> Vec<grooves_model::Album> {
    albums.into_iter().map(grooves_model::Album::from).collect()
}

/// A playlist can contain each album only once, and each album each song only once
fn validate_albums(albums: &[crate::api::playlist::Album]) -> GroovesResult<()> {
    let mut album_ids = HashSet::new();
    for album in albums {
        if !album_ids.insert(&album.spotify_id) {
            return Err(GroovesError::InvalidRequest);
        }

        let mut song_ids = HashSet::new();
        if !album
            .songs
            .iter()
            .all(|song| song_ids.insert(&song.spotify_id))
        {
            return Err(GroovesError::InvalidRequest);
        }
    }

    Ok(())
}

/// List the current user's playlists
#[utoipa::path(
    get,
    path = "/",
    tag = "playlists",
    responses(
        (status = 200, description = "The user's playlists", body = Vec<PlaylistSummary>),
        (status = 401, description = "Missing or invalid session token"),
        (status = 500, description = "Internal server error", body = String),
    ),
    security(("bearer" = [])),
)]
async fn get_playlists(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
) -> GroovesResult<Json<Vec<PlaylistSummary>>> {
    let playlists: Vec<PlaylistSummary> =
        sqlx::query_as("SELECT id, name FROM playlists WHERE user_id = ?")
            .bind(current_user.id)
            .fetch_all(&state.db_pool)
            .await?;

    Ok(Json(playlists))
}

/// Create a playlist
#[utoipa::path(
    post,
    path = "/",
    tag = "playlists",
    request_body = PlaylistRequest,
    responses(
        (status = 200, description = "The playlist", body = Playlist),
        (status = 400, description = "The same album appears twice, or the same song twice in an album"),
        (status = 401, description = "Missing or invalid session token"),
        (status = 500, description = "Internal server error", body = String),
    ),
    security(("bearer" = [])),
)]
#[debug_handler]
async fn create_playlist(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Json(payload): Json<PlaylistRequest>,
) -> GroovesResult<Json<Playlist>> {
    validate_albums(&payload.albums)?;

    let playlist: grooves_model::Playlist = sqlx::query_as(
        "INSERT INTO playlists (name, user_id, albums) VALUES (?, ?, ?) RETURNING *",
    )
    .bind(payload.name)
    .bind(current_user.id)
    .bind(sqlx::types::Json::from(into_model_albums(payload.albums)))
    .fetch_one(&state.db_pool)
    .await?;

    tracing::Span::current()
        .record("playlist_id", playlist.id)
        .record("playlist_name", playlist.name.as_str());

    Ok(Json(playlist.into()))
}

/// Get a playlist
#[utoipa::path(
    get,
    path = "/{playlist_id}",
    tag = "playlists",
    params(("playlist_id" = i32, Path)),
    responses(
        (status = 200, description = "The playlist", body = Playlist),
        (status = 401, description = "Missing or invalid session token"),
        (status = 404, description = "Playlist not found"),
        (status = 500, description = "Internal server error", body = String),
    ),
    security(("bearer" = [])),
)]
async fn get_playlist(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Path(playlist_id): Path<i32>,
) -> GroovesResult<Json<Playlist>> {
    tracing::Span::current().record("playlist_id", playlist_id);

    let playlist: grooves_model::Playlist =
        sqlx::query_as("SELECT * FROM playlists WHERE id = ? AND user_id = ?")
            .bind(playlist_id)
            .bind(current_user.id)
            .fetch_optional(&state.db_pool)
            .await?
            .ok_or(GroovesError::NotFound)?;

    Ok(Json(playlist.into()))
}

/// Replace a playlist's name and albums
#[utoipa::path(
    put,
    path = "/{playlist_id}",
    tag = "playlists",
    params(("playlist_id" = i32, Path)),
    request_body = PlaylistRequest,
    responses(
        (status = 200, description = "The playlist", body = Playlist),
        (status = 400, description = "The same album appears twice, or the same song twice in an album"),
        (status = 401, description = "Missing or invalid session token"),
        (status = 404, description = "Playlist not found"),
        (status = 500, description = "Internal server error", body = String),
    ),
    security(("bearer" = [])),
)]
async fn update_playlist(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Path(playlist_id): Path<i32>,
    Json(payload): Json<PlaylistRequest>,
) -> GroovesResult<Json<Playlist>> {
    tracing::Span::current().record("playlist_id", playlist_id);

    validate_albums(&payload.albums)?;

    let playlist: grooves_model::Playlist = sqlx::query_as(
        r#"UPDATE playlists
            SET name = ?, albums = ?
            WHERE id = ? AND user_id = ?
            RETURNING *"#,
    )
    .bind(payload.name)
    .bind(sqlx::types::Json::from(into_model_albums(payload.albums)))
    .bind(playlist_id)
    .bind(current_user.id)
    .fetch_optional(&state.db_pool)
    .await?
    .ok_or(GroovesError::NotFound)?;

    Ok(Json(playlist.into()))
}

/// Delete a playlist
#[utoipa::path(
    delete,
    path = "/{playlist_id}",
    tag = "playlists",
    params(("playlist_id" = i32, Path)),
    responses(
        (status = 200, description = "Playlist deleted"),
        (status = 401, description = "Missing or invalid session token"),
        (status = 404, description = "Playlist not found"),
        (status = 500, description = "Internal server error", body = String),
    ),
    security(("bearer" = [])),
)]
async fn delete_playlist(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Path(playlist_id): Path<i32>,
) -> GroovesResult<StatusCode> {
    tracing::Span::current().record("playlist_id", playlist_id);

    let res = sqlx::query("DELETE FROM playlists WHERE id = ? AND user_id = ?")
        .bind(playlist_id)
        .bind(current_user.id)
        .execute(&state.db_pool)
        .await?;

    if res.rows_affected() == 0 {
        Err(GroovesError::NotFound)
    } else {
        Ok(StatusCode::OK)
    }
}

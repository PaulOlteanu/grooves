use anyhow::anyhow;
use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use axum_macros::debug_handler;
use grooves_model::User;
use itertools::Itertools;
use rspotify::model::{AlbumId, SearchResult, SearchType};
use rspotify::prelude::{BaseClient, Id};
use tracing::debug;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::api::error::ErrorResponse;
use crate::api::playlist::{Album, Song};
use crate::api::spotify::{AlbumSearchResult, SearchQuery, SearchResponse};
use crate::error::{GroovesError, GroovesResult, spotify_status};

pub fn authed_routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(search))
        .routes(routes!(get_album))
}

/// Search Spotify for albums
#[utoipa::path(
    get,
    path = "/search",
    tag = "spotify",
    params(SearchQuery),
    responses(
        (status = 200, description = "Matching albums", body = SearchResponse),
        (status = 400, description = "Missing query"),
        (status = 401, description = "Missing or invalid session token", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    security(("bearer" = [])),
)]
#[debug_handler]
#[tracing::instrument(skip_all, fields(query = %query))]
async fn search(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Query(SearchQuery { q: query }): Query<SearchQuery>,
) -> GroovesResult<Json<SearchResponse>> {
    let token = current_user.token.ok_or(GroovesError::Unauthorized)?;

    let client = state.spotify.with_token(token.clone().into());

    debug!(query, "searching spotify for albums");
    let SearchResult::Albums(albums) = client
        .search(&query, SearchType::Album, None, None, None, None)
        .await?
    else {
        return Err(GroovesError::InternalError(anyhow!(
            "spotify search failed"
        )));
    };

    // Albums without an ID can't be added to a playlist, so skip them
    let albums: Vec<AlbumSearchResult> = albums
        .items
        .iter()
        .filter_map(|album| {
            Some(AlbumSearchResult {
                name: album.name.clone(),
                spotify_id: album.id.as_ref()?.id().to_owned(),
                image_url: get_min_image_url(&album.images).unwrap_or("").to_owned(),
            })
        })
        .collect();

    let new_token = client
        .get_token()
        .lock()
        .await
        .unwrap()
        .clone()
        .map(grooves_model::Token::from);
    if new_token != Some(token) {
        sqlx::query(r#"UPDATE users SET token = ? WHERE id = ?"#)
            .bind(sqlx::types::Json(new_token))
            .bind(current_user.id)
            .execute(&state.db_pool)
            .await?;
    }

    Ok(Json(SearchResponse { albums }))
}

/// Get an album and its tracks from Spotify
#[utoipa::path(
    get,
    path = "/album/{album_id}",
    tag = "spotify",
    params(("album_id" = String, Path, description = "Spotify album ID")),
    responses(
        (status = 200, description = "The album", body = Album),
        (status = 400, description = "Invalid album ID", body = ErrorResponse),
        (status = 401, description = "Missing or invalid session token", body = ErrorResponse),
        (status = 404, description = "Album not found", body = ErrorResponse),
        (status = 500, description = "Internal server error", body = ErrorResponse),
    ),
    security(("bearer" = [])),
)]
#[debug_handler]
#[tracing::instrument(skip_all, fields(album_id = %album_id))]
async fn get_album(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Path(album_id): Path<String>,
) -> GroovesResult<Json<Album>> {
    let album_id = AlbumId::from_id(album_id)
        .map_err(|_| GroovesError::InvalidRequest("invalid album ID".to_owned()))?;

    let token = current_user.token.ok_or(GroovesError::Unauthorized)?;

    let client = state.spotify.with_token(token.clone().into());

    debug!(%album_id, "getting album from spotify");
    let album =
        client
            .album(album_id, None)
            .await
            .map_err(|error| match spotify_status(&error) {
                // Spotify uses 400 for IDs that are well-formed but don't exist
                Some(400) => GroovesError::InvalidRequest("invalid album ID".to_owned()),
                Some(404) => GroovesError::NotFound,
                _ => error.into(),
            })?;
    let image_url = get_max_image_url(&album.images).unwrap_or("");

    // Tracks without an ID (e.g. local files) can't be played, so skip them
    let songs: Vec<Song> = album
        .tracks
        .items
        .iter()
        .filter_map(|s| {
            let artists = s.artists.iter().map(|a| &a.name).join(", ");

            Some(Song {
                name: s.name.clone(),
                artists,
                spotify_id: s.id.clone()?.into(),
            })
        })
        .collect();

    let new_token = client
        .get_token()
        .lock()
        .await
        .unwrap()
        .clone()
        .map(grooves_model::Token::from);
    if new_token != Some(token) {
        sqlx::query(r#"UPDATE users SET token = ? WHERE id = ?"#)
            .bind(sqlx::types::Json(new_token))
            .bind(current_user.id)
            .execute(&state.db_pool)
            .await?;
    }

    let artists = album.artists.iter().map(|a| &a.name).join(", ");
    let original_songs = album
        .tracks
        .items
        .iter()
        .filter_map(|t| t.id.clone())
        .map(Into::into)
        .collect();

    let response = Album {
        name: album.name,
        artists,
        image_url: image_url.to_owned(),
        spotify_id: album.id.into(),
        original_songs,
        songs,
    };

    Ok(Json(response))
}

fn get_min_image_url(images: &[rspotify::model::Image]) -> Option<&str> {
    images
        .iter()
        .min_by_key(|a| a.height.unwrap_or(0))
        .map(|img| &*img.url)
}

fn get_max_image_url(images: &[rspotify::model::Image]) -> Option<&str> {
    images
        .iter()
        .max_by_key(|a| a.height.unwrap_or(0))
        .map(|img| &*img.url)
}

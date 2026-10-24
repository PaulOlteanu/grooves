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

use crate::api::playlist::{Album, Song};
use crate::api::spotify::{AlbumSearchResult, SearchQuery, SearchResponse};
use crate::error::{GroovesError, GroovesResult};
use crate::util::spotify;
use crate::{AppState, middleware};

pub fn router(state: AppState) -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(search))
        .routes(routes!(get_album))
        .route_layer(axum::middleware::from_fn_with_state(
            state,
            middleware::auth::auth,
        ))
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
        (status = 401, description = "Missing or invalid session token"),
        (status = 500, description = "Internal server error", body = String),
    ),
    security(("bearer" = [])),
)]
#[debug_handler]
async fn search(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Query(SearchQuery { q: query }): Query<SearchQuery>,
) -> GroovesResult<Json<SearchResponse>> {
    let token = current_user.token.ok_or(GroovesError::Unauthorized)?;

    // TODO: Get this from the app state
    let client = spotify::client_with_token(token.clone());

    debug!(query, "searching spotify for albums");
    let SearchResult::Albums(albums) = client
        .search(&query, SearchType::Album, None, None, None, None)
        .await?
    else {
        return Err(GroovesError::InternalError(anyhow!(
            "spotify search failed"
        )));
    };

    let albums: Vec<AlbumSearchResult> = albums
        .items
        .iter()
        .map(|album| AlbumSearchResult {
            name: album.name.clone(),
            spotify_id: album.id.as_ref().unwrap().id().to_string(),
            image_url: get_min_image_url(&album.images).unwrap_or("").to_string(),
        })
        .collect();

    let new_token = client.get_token().lock().await.unwrap().clone();
    if new_token != Some(token) {
        sqlx::query(r#"UPDATE "user" SET token = $1 WHERE id = $2"#)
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
        (status = 401, description = "Missing or invalid session token"),
        (status = 500, description = "Internal server error", body = String),
    ),
    security(("bearer" = [])),
)]
#[debug_handler]
async fn get_album(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Path(album_id): Path<String>,
) -> GroovesResult<Json<Album>> {
    let token = current_user.token.ok_or(GroovesError::Unauthorized)?;

    // TODO: Get this from the app state
    let client = spotify::client_with_token(token.clone());

    debug!(album_id, "getting album from spotify");
    let album = client.album(AlbumId::from_id(album_id)?, None).await?;
    let image_url = get_max_image_url(&album.images).unwrap_or("");

    let songs: Vec<Song> = album
        .tracks
        .items
        .iter()
        .map(|s| {
            let artists = s.artists.iter().map(|a| &a.name).join(", ");

            Song {
                name: s.name.clone(),
                artists,
                spotify_id: s.id.as_ref().unwrap().clone(),
            }
        })
        .collect();

    let new_token = client.get_token().lock().await.unwrap().clone();
    if new_token != Some(token) {
        sqlx::query(r#"UPDATE "user" SET token = $1 WHERE id = $2"#)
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
        .collect();

    let response = Album {
        name: album.name,
        artists,
        image_url: image_url.to_string(),
        spotify_id: album.id,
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

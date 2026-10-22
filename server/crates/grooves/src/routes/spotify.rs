use std::collections::HashMap;

use anyhow::anyhow;
use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Extension, Json, Router};
use axum_macros::debug_handler;
use grooves_model::{Album, Song, User};
use itertools::Itertools;
use rspotify::model::{AlbumId, SearchResult, SearchType};
use rspotify::prelude::{BaseClient, Id};
use serde::Serialize;
use serde_json::json;
use tracing::debug;

use crate::error::{GroovesError, GroovesResult};
use crate::util::spotify;
use crate::{AppState, middleware};

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/search", get(search))
        .route("/album/{album_id}", get(get_album))
        .route_layer(axum::middleware::from_fn_with_state(
            state,
            middleware::auth::auth,
        ))
}

#[derive(Debug, Serialize)]
struct SearchResponse {
    name: String,
    spotify_id: String,
    image_url: String,
}

#[debug_handler]
async fn search(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Query(params): Query<HashMap<String, String>>,
) -> GroovesResult<impl IntoResponse> {
    let query = params
        .get("q")
        .ok_or(GroovesError::InternalError(anyhow!("Invalid query")))?;

    let token = current_user.token.ok_or(GroovesError::Unauthorized)?;

    // TODO: Get this from the app state
    let client = spotify::client_with_token(token.clone());

    debug!(query, "searching spotify for albums");
    let SearchResult::Albums(albums) = client
        .search(query, SearchType::Album, None, None, None, None)
        .await?
    else {
        return Err(GroovesError::InternalError(anyhow!(
            "spotify search failed"
        )));
    };

    let albums: Vec<SearchResponse> = albums
        .items
        .iter()
        .map(|album| SearchResponse {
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

    Ok(Json(json!({"albums": albums})))
}

#[debug_handler]
async fn get_album(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
    Path(album_id): Path<String>,
) -> GroovesResult<impl IntoResponse> {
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

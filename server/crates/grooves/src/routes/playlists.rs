use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::{Extension, Json};
use axum_macros::debug_handler;
use grooves_model::User;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::api::playlist::{Playlist, PlaylistRequest};
use crate::error::{GroovesError, GroovesResult};
use crate::{AppState, middleware};

pub fn router(state: AppState) -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_playlists, create_playlist))
        .routes(routes!(get_playlist, update_playlist, delete_playlist))
        .route_layer(axum::middleware::from_fn_with_state(
            state,
            middleware::auth::auth,
        ))
}

fn into_model_albums(albums: Vec<crate::api::playlist::Album>) -> Vec<grooves_model::Album> {
    albums.into_iter().map(grooves_model::Album::from).collect()
}

/// List the current user's playlists
#[utoipa::path(
    get,
    path = "/",
    tag = "playlists",
    responses(
        (status = 200, description = "The user's playlists", body = Vec<Playlist>),
        (status = 401, description = "Missing or invalid session token"),
        (status = 500, description = "Internal server error", body = String),
    ),
    security(("bearer" = [])),
)]
async fn get_playlists(
    State(state): State<AppState>,
    Extension(current_user): Extension<User>,
) -> GroovesResult<Json<Vec<Playlist>>> {
    let playlists: Vec<grooves_model::Playlist> =
        sqlx::query_as("SELECT * FROM playlist WHERE owner_id = $1")
            .bind(current_user.id)
            .fetch_all(&state.db_pool)
            .await?;

    Ok(Json(playlists.into_iter().map(Playlist::from).collect()))
}

/// Create a playlist
#[utoipa::path(
    post,
    path = "/",
    tag = "playlists",
    request_body = PlaylistRequest,
    responses(
        (status = 200, description = "The playlist", body = Playlist),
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
    let playlist: grooves_model::Playlist = sqlx::query_as(
        "INSERT INTO playlist (name, owner_id, albums) VALUES ($1, $2, $3) RETURNING *",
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
        sqlx::query_as("SELECT * FROM playlist WHERE id = $1 AND owner_id = $2")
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

    let playlist: grooves_model::Playlist = sqlx::query_as(
        r#"UPDATE playlist
            SET name = $1, albums = $2
            WHERE id = $3 AND owner_id = $4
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

    let res = sqlx::query("DELETE FROM playlist WHERE id = $1 AND owner_id = $2")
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

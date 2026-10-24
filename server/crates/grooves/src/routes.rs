use std::sync::Arc;

use axum::extract::Request;
use axum::http::Method;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::routing::get;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};
use utoipa_axum::router::OpenApiRouter;

use crate::{AppState, api};

mod auth;
mod backfill;
mod player;
mod playlists;
mod spotify;

#[derive(OpenApi)]
#[openapi(
    modifiers(&BearerAuth),
    // Only sent over the player websocket, so it isn't picked up from any handler
    components(schemas(api::player::PlaybackInfo)),
)]
struct ApiDoc;

/// Registers the `bearer` security scheme used by authenticated endpoints
struct BearerAuth;

impl Modify for BearerAuth {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
        );
    }
}

pub fn router(state: AppState) -> OpenApiRouter<AppState> {
    let frontend_url = std::env::var("FRONTEND_URL").unwrap();

    let allowed_urls = [
        "http://localhost:5173".parse().unwrap(),
        "http://127.0.0.1:5173".parse().unwrap(),
        frontend_url.parse().unwrap(),
    ];

    let cors = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE])
        .allow_origin(allowed_urls);

    OpenApiRouter::<AppState>::with_openapi(ApiDoc::openapi())
        .route("/", get(|| async { "Hello, World!" }))
        .nest("/auth", auth::router())
        .nest("/player", player::router(Arc::clone(&state)))
        .nest("/playlists", playlists::router(Arc::clone(&state)))
        .nest("/spotify", spotify::router(Arc::clone(&state)))
        .nest("/backfill", backfill::router(state))
        .layer(cors)
        .layer(
            TraceLayer::new_for_http().make_span_with(|request: &Request| {
                tracing::info_span!(
                    "request",
                    method = %request.method(),
                    path = %request.uri().path(),
                    user_id = tracing::field::Empty,
                )
            }),
        )
}

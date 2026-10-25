use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::Method;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::routing::get;
use tower_http::cors::CorsLayer;
use tower_http::trace::{DefaultOnFailure, DefaultOnResponse, TraceLayer};
use tracing::Level;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};
use utoipa_axum::router::OpenApiRouter;

use crate::{AppState, api, middleware};

mod auth;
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

/// Builds the API routes, passing every authenticated group through `with_auth`
fn api_routes(
    with_auth: impl Fn(OpenApiRouter<AppState>) -> OpenApiRouter<AppState>,
) -> OpenApiRouter<AppState> {
    OpenApiRouter::<AppState>::with_openapi(ApiDoc::openapi())
        .route("/", get(|| async { "Hello, World!" }))
        .nest("/auth", auth::routes())
        .nest(
            "/player",
            with_auth(player::authed_routes()).merge(player::public_routes()),
        )
        .nest("/playlists", with_auth(playlists::authed_routes()))
        .nest("/spotify", with_auth(spotify::authed_routes()))
}

/// The OpenAPI spec, which doesn't depend on the auth middleware
pub fn openapi() -> utoipa::openapi::OpenApi {
    api_routes(|routes| routes).into_openapi()
}

pub fn router(state: AppState) -> Router<AppState> {
    let (router, _openapi) = api_routes(|routes| {
        routes.route_layer(axum::middleware::from_fn_with_state(
            Arc::clone(&state),
            middleware::auth::auth,
        ))
    })
    .split_for_parts();

    let allowed_urls = [
        "http://localhost:5173".parse().unwrap(),
        "http://127.0.0.1:5173".parse().unwrap(),
        state
            .config
            .frontend_url
            .parse()
            .expect("FRONTEND_URL is validated in Config::load"),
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

    let trace = TraceLayer::new_for_http()
        .make_span_with(|request: &Request| {
            tracing::info_span!(
                "request",
                method = %request.method(),
                path = %request.uri().path(),
                user_id = tracing::field::Empty,
            )
        })
        // One line per request with its status and latency
        .on_response(DefaultOnResponse::new().level(Level::INFO))
        .on_failure(DefaultOnFailure::new().level(Level::WARN));

    router.layer(cors).layer(trace)
}

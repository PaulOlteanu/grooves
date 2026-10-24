use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use grooves_player::registry::ControllerRegistry;
use grooves_player::spotify::SpotifyClients;
use grooves_server::config::Config;
use grooves_server::routes;
use grooves_server::state::State;
use sqlx::pool::PoolOptions;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
use sqlx::{ConnectOptions, SqlitePool};
use tracing::{error, info};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() {
    let filter = match std::env::var("RUST_LOG").as_deref() {
        Ok("TRACE") => "trace",
        Ok("DEBUG") => {
            "grooves_server=debug,grooves_player=debug,tower_http=debug,axum::rejection=trace"
        }
        Ok("INFO") => "info,tower_http=warn,axum::rejection=info,rspotify_http=warn,rspotify=warn",
        Ok("WARN") => "warn",
        Ok("ERROR") => "error",
        _ => "grooves_server=debug,grooves_player=debug,tower_http=debug,axum::rejection=trace",
    };

    let filter = EnvFilter::new(filter);
    let subscriber = tracing_subscriber::fmt::layer();

    tracing_subscriber::registry()
        .with(filter)
        .with(subscriber)
        .init();

    let config = match Config::load() {
        Ok(config) => config,
        Err(err) => {
            error!("{err}");
            std::process::exit(1);
        }
    };

    info!(?config, "loaded config");

    if let Some(database_dir) = config.database_path.parent() {
        tokio::fs::create_dir_all(database_dir)
            .await
            .expect("failed to create database directory");
    }

    let connection_options = SqliteConnectOptions::new()
        .filename(&config.database_path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5))
        .log_statements(tracing::log::LevelFilter::Debug);

    info!("webserver connecting to database");

    let db_pool: SqlitePool = PoolOptions::new()
        .max_connections(4)
        .connect_with(connection_options)
        .await
        .expect("failed connecting to sqlite");

    info!("running database migrations");

    // TODO: Not embed all migrations into the binary
    sqlx::migrate!("../../migrations")
        .run(&db_pool)
        .await
        .expect("failed to run migrations");

    let spotify = SpotifyClients::new(
        &config.spotify.client_id,
        &config.spotify.client_secret,
        format!("{}/callback", config.frontend_url),
    );

    let state = Arc::new(State {
        config,
        db_pool,
        controller_registry: ControllerRegistry::new(),
        spotify,
    });

    let router = routes::router(Arc::clone(&state)).with_state(Arc::clone(&state));

    let addr = SocketAddr::new("0.0.0.0".parse().unwrap(), state.config.port);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    info!("starting grooves!");

    axum::serve(listener, router)
        .await
        .expect("couldn't create server");
}

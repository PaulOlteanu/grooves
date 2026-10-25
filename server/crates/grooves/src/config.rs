use std::path::PathBuf;

use anyhow::Context;
use axum::http::HeaderValue;
use derive_more::Debug;
use figment::Figment;
use figment::providers::Env;
use serde::Deserialize;

const ENV_KEYS: &[(&str, &str)] = &[
    ("GROOVES_PORT", "port"),
    ("DATABASE_PATH", "database_path"),
    ("FRONTEND_URL", "frontend_url"),
    ("RSPOTIFY_CLIENT_ID", "spotify.client_id"),
    ("RSPOTIFY_CLIENT_SECRET", "spotify.client_secret"),
];

#[derive(Debug, Deserialize)]
pub struct Config {
    pub port: u16,
    pub database_path: PathBuf,
    pub frontend_url: String,
    pub spotify: SpotifyConfig,
}

#[derive(Debug, Deserialize)]
pub struct SpotifyConfig {
    pub client_id: String,
    #[debug(skip)]
    pub client_secret: String,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let mut config: Self = Self::figment().extract()?;

        // Browsers send the origin without a trailing slash, and the Spotify redirect URI is
        // built by appending to this
        config.frontend_url = config.frontend_url.trim_end_matches('/').to_owned();
        HeaderValue::from_str(&config.frontend_url)
            .context("FRONTEND_URL is not a valid origin")?;

        Ok(config)
    }

    fn figment() -> Figment {
        let env = Env::raw().filter_map(|key| {
            ENV_KEYS
                .iter()
                .find(|(var, _)| key == *var)
                .map(|(_, path)| (*path).into())
        });

        Figment::from(env)
    }
}

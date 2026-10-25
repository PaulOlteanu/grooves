use std::path::PathBuf;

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
        Ok(Self::figment().extract()?)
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

use grooves_player::registry::ControllerRegistry;
use grooves_player::spotify::SpotifyClients;
use sqlx::SqlitePool;

use crate::config::Config;

pub struct State {
    pub config: Config,
    pub db_pool: SqlitePool,
    pub controller_registry: ControllerRegistry,
    pub spotify: SpotifyClients,
}

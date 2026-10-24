use grooves_player::registry::ControllerRegistry;
use sqlx::SqlitePool;

pub struct State {
    pub db_pool: SqlitePool,
    pub controller_registry: ControllerRegistry,
}

use grooves_player::registry::ControllerRegistry;
use sqlx::PgPool;

pub struct State {
    pub db_pool: PgPool,
    pub controller_registry: ControllerRegistry,
}

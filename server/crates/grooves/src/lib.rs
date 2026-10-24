use std::sync::Arc;

mod api;
pub mod config;
mod error;
mod middleware;
pub mod routes;
pub mod state;
mod util;

use state::State;

pub type AppState = Arc<State>;

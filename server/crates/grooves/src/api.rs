//! Request and response types for the HTTP API.
//!
//! These are deliberately separate from the model and player types so that the
//! wire format (and its OpenAPI schema) can evolve independently of them.

pub mod auth;
pub mod backfill;
pub mod player;
pub mod playlist;
pub mod spotify;

use rspotify::Token;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// TODO: Only store refresh token (encrypted), only create 1 client at a time and store that in the app state
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i32,
    pub spotify_id: String,
    #[sqlx(json)]
    pub token: Option<Token>,
}

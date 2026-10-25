use derive_more::Debug;
use sqlx::FromRow;

use crate::{Token, UserId};

// TODO: Only store refresh token (encrypted) and its creation date, only create 1 client at a time and store that in the app state
// On the server itself, we should invalidate all user sessions at like half the refresh token expiry to force the user to
// sign in again so that the refresh token never expires during playback. Maybe we can just throw that in the auth middleware?
// (and eventually a cron job or something)
#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct User {
    pub id: i32,
    pub spotify_id: UserId,
    #[sqlx(json(nullable))]
    #[debug(skip)]
    pub token: Option<Token>,
}

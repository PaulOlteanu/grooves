use std::collections::HashSet;
use std::fmt;

use chrono::{DateTime, Duration, Utc};
use derive_more::Debug;
use rspotify_model::idtypes::Id;
use serde::{Deserialize, Deserializer, Serialize};

/// Mirrors `rspotify::model::UserId`
///
/// Any string is a valid user ID, so this can also be loaded directly from the database.
#[derive(sqlx::Type)]
#[sqlx(transparent)]
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct UserId(String);

impl UserId {
    pub fn id(&self) -> &str {
        &self.0
    }

    pub fn uri(&self) -> String {
        format!("spotify:user:{}", self.0)
    }
}

/// Displaying the ID shows its URI, same as `rspotify`
impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.uri())
    }
}

/// Accepts either an ID or a URI, same as `rspotify`
impl<'de> Deserialize<'de> for UserId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        rspotify_model::UserId::deserialize(deserializer).map(Self::from)
    }
}

impl From<rspotify_model::UserId<'_>> for UserId {
    fn from(id: rspotify_model::UserId<'_>) -> Self {
        Self(id.id().to_owned())
    }
}

impl From<UserId> for rspotify_model::UserId<'static> {
    fn from(id: UserId) -> Self {
        Self::from_id(id.0).expect("every string is a valid user ID")
    }
}

/// Mirrors `rspotify::model::AlbumId`
///
/// This can only be created from the `rspotify` type (directly or through deserialization),
/// so it is always valid, and converting back into the `rspotify` type can't fail.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct AlbumId(String);

impl AlbumId {
    pub fn id(&self) -> &str {
        &self.0
    }

    pub fn uri(&self) -> String {
        format!("spotify:album:{}", self.0)
    }
}

/// Displaying the ID shows its URI, same as `rspotify`
impl fmt::Display for AlbumId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.uri())
    }
}

/// Accepts either an ID or a URI, same as `rspotify`
impl<'de> Deserialize<'de> for AlbumId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        rspotify_model::AlbumId::deserialize(deserializer).map(Self::from)
    }
}

impl From<rspotify_model::AlbumId<'_>> for AlbumId {
    fn from(id: rspotify_model::AlbumId<'_>) -> Self {
        Self(id.id().to_owned())
    }
}

impl From<AlbumId> for rspotify_model::AlbumId<'static> {
    fn from(id: AlbumId) -> Self {
        Self::from_id(id.0).expect("ID was already validated by rspotify")
    }
}

/// Mirrors `rspotify::model::TrackId`
///
/// This can only be created from the `rspotify` type (directly or through deserialization),
/// so it is always valid, and converting back into the `rspotify` type can't fail.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct TrackId(String);

impl TrackId {
    pub fn id(&self) -> &str {
        &self.0
    }

    pub fn uri(&self) -> String {
        format!("spotify:track:{}", self.0)
    }
}

/// Displaying the ID shows its URI, same as `rspotify`
impl fmt::Display for TrackId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.uri())
    }
}

/// Accepts either an ID or a URI, same as `rspotify`
impl<'de> Deserialize<'de> for TrackId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        rspotify_model::TrackId::deserialize(deserializer).map(Self::from)
    }
}

impl From<rspotify_model::TrackId<'_>> for TrackId {
    fn from(id: rspotify_model::TrackId<'_>) -> Self {
        Self(id.id().to_owned())
    }
}

impl From<TrackId> for rspotify_model::TrackId<'static> {
    fn from(id: TrackId) -> Self {
        Self::from_id(id.0).expect("ID was already validated by rspotify")
    }
}

/// Mirrors `rspotify::Token`, and (de)serializes the same way
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "rspotify_model::Token", into = "rspotify_model::Token")]
pub struct Token {
    #[debug(skip)]
    pub access_token: String,
    pub expires_in: Duration,
    pub expires_at: Option<DateTime<Utc>>,
    #[debug(skip)]
    pub refresh_token: Option<String>,
    pub scopes: HashSet<String>,
}

impl From<rspotify_model::Token> for Token {
    fn from(token: rspotify_model::Token) -> Self {
        Self {
            access_token: token.access_token,
            expires_in: token.expires_in,
            expires_at: token.expires_at,
            refresh_token: token.refresh_token,
            scopes: token.scopes,
        }
    }
}

impl From<Token> for rspotify_model::Token {
    fn from(token: Token) -> Self {
        Self {
            access_token: token.access_token,
            expires_in: token.expires_in,
            expires_at: token.expires_at,
            refresh_token: token.refresh_token,
            scopes: token.scopes,
        }
    }
}

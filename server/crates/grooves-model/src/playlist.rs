use derive_more::Display;
use rspotify::model::{AlbumId, TrackId};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Clone, Debug, Display, PartialEq, Eq, Serialize, Deserialize, FromRow)]
#[display("Playlist {{ id: {}, name: {} }}", id, name)]
pub struct Playlist {
    pub id: i32,
    pub name: String,
    pub owner_id: i32,
    #[sqlx(json)]
    pub albums: Vec<Album>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Album {
    pub name: String,
    pub image_url: String,
    pub artists: String,
    pub spotify_id: AlbumId<'static>,
    pub original_songs: Vec<TrackId<'static>>,
    pub songs: Vec<Song>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Song {
    pub name: String,
    pub artists: String,
    pub spotify_id: TrackId<'static>,
}

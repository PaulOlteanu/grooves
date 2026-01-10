use rspotify::model::TrackId;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, FromRow)]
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
    pub songs: Vec<Song>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Song {
    pub name: String,
    pub image_url: String,
    pub artists: String,
    pub spotify_id: TrackId<'static>,
}

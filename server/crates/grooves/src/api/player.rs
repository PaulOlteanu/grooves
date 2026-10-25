use rspotify::model::{AlbumId, TrackId};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Debug, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PlayerCommand {
    /// Start playing a playlist, optionally from a specific album and song
    Play {
        playlist_id: i32,
        album_index: Option<usize>,
        song_index: Option<usize>,
    },
    NextAlbum,
    PrevAlbum,
}

/// Sent over the player websocket whenever playback changes
#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct PlaybackInfo {
    pub image_url: String,
    pub song_name: String,
    pub album_name: String,
    pub artists: String,
    /// The playlist being played
    pub playlist_id: i32,
    /// Spotify album ID of the playing album
    #[schema(value_type = String)]
    pub album_spotify_id: AlbumId<'static>,
    /// Spotify track ID of the playing song
    #[schema(value_type = String)]
    pub song_spotify_id: TrackId<'static>,
}

impl From<grooves_player::controller::PlaybackInfo> for PlaybackInfo {
    fn from(info: grooves_player::controller::PlaybackInfo) -> Self {
        Self {
            image_url: info.image_url,
            song_name: info.song_name,
            album_name: info.album_name,
            artists: info.artists,
            playlist_id: info.playlist_id,
            album_spotify_id: info.album_spotify_id,
            song_spotify_id: info.song_spotify_id,
        }
    }
}

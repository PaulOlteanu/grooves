use rspotify::model::{AlbumId, TrackId};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Clone, Debug, Serialize, ToSchema)]
pub struct Playlist {
    pub id: i32,
    pub name: String,
    pub albums: Vec<Album>,
}

/// A playlist without its albums, for listing playlists
#[derive(Clone, Debug, Serialize, ToSchema, FromRow)]
pub struct PlaylistSummary {
    pub id: i32,
    pub name: String,
}

/// Used for both creating and updating a playlist
#[derive(Clone, Debug, Deserialize, ToSchema)]
pub struct PlaylistRequest {
    pub name: String,
    pub albums: Vec<Album>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Album {
    pub name: String,
    pub image_url: String,
    pub artists: String,
    /// Spotify album ID. Spotify URIs are also accepted in requests.
    #[schema(value_type = String)]
    pub spotify_id: AlbumId<'static>,
    /// Spotify track IDs of the album's full tracklist
    #[schema(value_type = Vec<String>)]
    pub original_songs: Vec<TrackId<'static>>,
    pub songs: Vec<Song>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct Song {
    pub name: String,
    pub artists: String,
    /// Spotify track ID. Spotify URIs are also accepted in requests.
    #[schema(value_type = String)]
    pub spotify_id: TrackId<'static>,
}

impl From<grooves_model::Playlist> for Playlist {
    fn from(playlist: grooves_model::Playlist) -> Self {
        Self {
            id: playlist.id,
            name: playlist.name,
            albums: playlist.albums.into_iter().map(Album::from).collect(),
        }
    }
}

impl From<grooves_model::Album> for Album {
    fn from(album: grooves_model::Album) -> Self {
        Self {
            name: album.name,
            image_url: album.image_url,
            artists: album.artists,
            spotify_id: album.spotify_id,
            original_songs: album.original_songs,
            songs: album.songs.into_iter().map(Song::from).collect(),
        }
    }
}

impl From<Album> for grooves_model::Album {
    fn from(album: Album) -> Self {
        Self {
            name: album.name,
            image_url: album.image_url,
            artists: album.artists,
            spotify_id: album.spotify_id,
            original_songs: album.original_songs,
            songs: album
                .songs
                .into_iter()
                .map(grooves_model::Song::from)
                .collect(),
        }
    }
}

impl From<grooves_model::Song> for Song {
    fn from(song: grooves_model::Song) -> Self {
        Self {
            name: song.name,
            artists: song.artists,
            spotify_id: song.spotify_id,
        }
    }
}

impl From<Song> for grooves_model::Song {
    fn from(song: Song) -> Self {
        Self {
            name: song.name,
            artists: song.artists,
            spotify_id: song.spotify_id,
        }
    }
}

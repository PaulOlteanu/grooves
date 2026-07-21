use derive_more::Display;
use grooves_model::Playlist;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Display, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    #[display("Play {{ playlist_id: {}, album_index: {:?}, song_index: {:?} }}", playlist.id, album_index, song_index)]
    Play {
        playlist: Playlist,
        album_index: Option<usize>,
        song_index: Option<usize>,
    },
    NextAlbum,
    PrevAlbum,
}

use grooves_model::Playlist;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    Play {
        playlist: Playlist,
        album_index: Option<usize>,
        song_index: Option<usize>,
    },
    NextAlbum,
    PrevAlbum,
}

use futures_util::Stream;
use grooves_model::{Album, TrackId};

mod spotify;

pub use spotify::{MakeSpotifyConnector, SpotifyConnector};

#[derive(Clone, Debug)]
pub enum ConnectorEvent {
    // Paused,
    // Resumed,
    // Stopped,
    SongChange {
        track_id: TrackId,
    },
    AlbumEnd,

    /// Playback that was started didn't begin in time, and nothing is playing
    /// (e.g. the album is no longer available).
    PlaybackFailed,

    /// The connector gave up trying to watch playback after repeated failures.
    /// The connector should be considered unusable, and recreated.
    ConnectionFailed,
}

pub type ConnectorStream =
    Box<dyn Stream<Item = anyhow::Result<ConnectorEvent>> + Unpin + Send + 'static>;

/// A connector is a generic interface over playback on an arbitrary platform.
///
/// It is generally intended to map 1-to-1 to something interested in the state of playback.
/// It should not be opinionated about the state of playback, it should strictly provide
/// events to subscribers so that _they_ can decide what to do.
///
/// In concrete terms, it should be used by a `Controller` to watch and change playback.
#[async_trait::async_trait]
pub trait Connector: Send {
    /// A stream of playback events.
    ///
    /// Once this returns an error, the entire `Connector` should be considered
    /// unusable, and recreated.
    async fn subscribe(&self) -> ConnectorStream;

    async fn play_album(&self, album: &Album, start_index: Option<usize>) -> anyhow::Result<()>;
}

pub trait MakeConnector: Send {
    type Connector: Connector;

    fn make_connector(&mut self, user_id: i32) -> Self::Connector;
}

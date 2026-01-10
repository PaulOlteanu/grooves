use futures_util::Stream;
use grooves_model::Album;
use rspotify::model::TrackId;

mod spotify;

pub use spotify::{MakeSpotifyConnector, SpotifyConnector};

#[derive(Clone, Debug)]
pub enum ConnectorEvent {
    // Paused,
    // Resumed,
    // Stopped,
    SongChange { track_id: TrackId<'static> },
    AlbumEnd,
}

pub type ConnectorStream =
    Box<dyn Stream<Item = anyhow::Result<ConnectorEvent>> + Unpin + Send + 'static>;

#[async_trait::async_trait]
pub trait Connector: Send {
    async fn subscribe(&self) -> ConnectorStream;

    async fn play_album(&self, album: &Album) -> anyhow::Result<()>;
}

pub trait MakeConnector: Send {
    type Connector: Connector;

    fn make_connector(&mut self) -> Self::Connector;
}

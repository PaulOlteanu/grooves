use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, bail};
use futures_util::TryStreamExt;
use grooves_model::{Album, TrackId};
use rspotify::model::{FullTrack, Offset, PlayableItem, RepeatState};
use rspotify::prelude::OAuthClient;
use rspotify::{AuthCodeSpotify, Token};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_util::task::AbortOnDropHandle;
use tracing::{info, trace, warn};
use uuid::Uuid;

use crate::connector::{Connector, ConnectorEvent, ConnectorStream, MakeConnector};
use crate::spotify::SpotifyClients;

pub struct MakeSpotifyConnector {
    spotify_clients: SpotifyClients,
    spotify_token: Token,
}

impl MakeSpotifyConnector {
    pub fn new(spotify_clients: SpotifyClients, spotify_token: Token) -> Self {
        Self {
            spotify_clients,
            spotify_token,
        }
    }
}

impl MakeConnector for MakeSpotifyConnector {
    type Connector = SpotifyConnector;

    fn make_connector(&mut self, user_id: i32) -> Self::Connector {
        let client = self.spotify_clients.with_token(self.spotify_token.clone());

        SpotifyConnector::new(client, user_id)
    }
}

// TODO: This will need to wrap our own client that ensures we have a single `AuthCodeSpotify`
//       per user for the _entire_ application, so that we can have one single source of token refreshing.
//       That means the `MakeSpotifyConnector` will just take that client instead of a token.
pub struct SpotifyConnector {
    connector_id: Uuid,
    spotify_client: AuthCodeSpotify,
    event_receiver: broadcast::Receiver<ConnectorEvent>,
    current_album: Arc<Mutex<Option<Album>>>,
    _monitor: AbortOnDropHandle<()>,
}

impl SpotifyConnector {
    pub fn new(spotify_client: AuthCodeSpotify, user_id: i32) -> Self {
        let connector_id = Uuid::new_v4();

        let (event_sender, event_receiver) = broadcast::channel(64);

        let current_album = Arc::new(Mutex::new(None));

        let monitor = SpotifyMonitor {
            connector_id,
            user_id,
            spotify_client: spotify_client.clone(),
            event_sender,
            current_album: Arc::clone(&current_album),
            current_track_id: None,
        };
        let monitor = tokio::spawn(monitor.run());
        let monitor = AbortOnDropHandle::new(monitor);

        Self {
            connector_id,
            spotify_client,
            event_receiver,
            current_album,
            _monitor: monitor,
        }
    }

    pub fn id(&self) -> Uuid {
        self.connector_id
    }
}

#[async_trait::async_trait]
impl Connector for SpotifyConnector {
    async fn subscribe(&self) -> ConnectorStream {
        let receiver = self.event_receiver.resubscribe();

        Box::new(BroadcastStream::new(receiver).map_err(anyhow::Error::from))
    }

    async fn play_album(&self, album: &Album, start_index: Option<usize>) -> anyhow::Result<()> {
        self.spotify_client
            .repeat(RepeatState::Off, None)
            .await
            .context("failed to disable repeat")?;
        self.spotify_client
            .shuffle(false, None)
            .await
            .context("failed to disable shuffle")?;

        let offset = match start_index {
            Some(index) => {
                if let Some(id) = album.songs.get(index).map(|s| &s.spotify_id) {
                    Some(Offset::Uri(id.uri()))
                } else {
                    album.original_songs.first().map(|id| Offset::Uri(id.uri()))
                }
            }

            None => album.original_songs.first().map(|id| Offset::Uri(id.uri())),
        };

        self.spotify_client
            .start_context_playback(
                rspotify::model::AlbumId::from(album.spotify_id.clone()).into(),
                None,
                offset,
                None,
            )
            .await
            .context("failed to begin playback")?;

        *self.current_album.lock().unwrap() = Some(album.clone());

        Ok(())
    }
}

/// A task that is responsible for polling Spotify's API to watch for the state of playback
/// and sending notifications when it changes.
struct SpotifyMonitor {
    connector_id: Uuid,
    user_id: i32,
    spotify_client: AuthCodeSpotify,
    event_sender: broadcast::Sender<ConnectorEvent>,
    current_album: Arc<Mutex<Option<Album>>>,
    current_track_id: Option<TrackId>,
}

impl SpotifyMonitor {
    #[tracing::instrument(
        name = "SpotifyMonitor::run",
        skip(self),
        fields(connector_id = %self.connector_id, user_id = %self.user_id)
    )]
    async fn run(mut self) {
        let mut failures = 0;

        loop {
            match self.tick().await {
                Ok(_) => failures = 0,
                Err(error) => {
                    info!(%error, "monitor tick failed");

                    failures += 1;
                    if failures >= 5 {
                        warn!("Spotify monitor giving up after repeated failures");
                        let _ = self.event_sender.send(ConnectorEvent::ConnectionFailed);
                        break;
                    }
                }
            }

            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }

    async fn tick(&mut self) -> anyhow::Result<()> {
        let Some(playback) = self
            .spotify_client
            .current_playback(None, None::<Vec<_>>)
            .await
            .context("failed to get current playback")?
        else {
            return Ok(());
        };

        // TODO: Probably some way around this clone
        let Some(current_album) = self.current_album.lock().unwrap().clone() else {
            return Ok(());
        };

        // TODO: This should probably actually send a notification
        let Some(PlayableItem::Track(FullTrack {
            id: Some(track_id), ..
        })) = playback.item
        else {
            bail!("couldn't get current playback id");
        };
        let track_id = TrackId::from(track_id);

        // If the playing song changed, send an event
        if self
            .current_track_id
            .as_ref()
            .is_none_or(|id| *id != track_id)
        {
            trace!("song changed");

            self.current_track_id = Some(track_id.clone());
            let _ = self.event_sender.send(ConnectorEvent::SongChange {
                track_id: track_id.clone(),
            });
        }

        // If the playback stopped at the first song of the album with 0 progress,
        // then we consider the album finished
        if !playback.is_playing
            && let Some(prog) = playback.progress
            && prog.is_zero()
            && current_album.songs[0].spotify_id == track_id
        {
            trace!("album finished");

            let _ = self.event_sender.send(ConnectorEvent::AlbumEnd);
        }

        Ok(())
    }
}

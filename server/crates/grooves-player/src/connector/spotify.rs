use std::time::Duration;

use anyhow::{Context, bail};
use futures_util::TryStreamExt;
use grooves_model::Album;
use rspotify::model::{FullTrack, PlayableItem, RepeatState, TrackId};
use rspotify::prelude::OAuthClient;
use rspotify::{AuthCodeSpotify, Token};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_util::task::AbortOnDropHandle;
use tracing::info;

use crate::connector::{Connector, ConnectorEvent, ConnectorStream, MakeConnector};
use crate::util;

pub struct MakeSpotifyConnector {
    spotify_token: Token,
}

impl MakeSpotifyConnector {
    pub fn new(spotify_token: Token) -> Self {
        Self { spotify_token }
    }
}

impl MakeConnector for MakeSpotifyConnector {
    type Connector = SpotifyConnector;

    fn make_connector(&mut self) -> Self::Connector {
        let client = util::client_with_token(self.spotify_token.clone());

        SpotifyConnector::new(client)
    }
}

pub struct SpotifyConnector {
    spotify_client: AuthCodeSpotify,
    event_sender: broadcast::Sender<ConnectorEvent>,
    _monitor: AbortOnDropHandle<()>,
}

impl SpotifyConnector {
    pub fn new(spotify_client: AuthCodeSpotify) -> Self {
        let (event_sender, _) = broadcast::channel(64);

        let monitor = SpotifyMonitor {
            spotify_client: spotify_client.clone(),
            event_sender: event_sender.clone(),
            current_album: None,
            current_track_id: None,
        };
        let monitor = tokio::spawn(monitor.run());
        let monitor = AbortOnDropHandle::new(monitor);

        Self {
            spotify_client,
            event_sender,
            _monitor: monitor,
        }
    }
}

struct SpotifyMonitor {
    spotify_client: AuthCodeSpotify,
    event_sender: broadcast::Sender<ConnectorEvent>,
    current_album: Option<Album>,
    current_track_id: Option<TrackId<'static>>,
}

impl SpotifyMonitor {
    async fn run(mut self) {
        let mut failures = 0;

        loop {
            match self.tick().await {
                Ok(_) => failures = 0,
                Err(error) => {
                    info!(%error, "monitor tick failed");

                    failures += 1;
                    if failures >= 5 {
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

        let Some(current_album) = self.current_album.as_ref() else {
            return Ok(());
        };

        let Some(PlayableItem::Track(FullTrack {
            id: Some(track_id), ..
        })) = playback.item
        else {
            bail!("couldn't get current playback id");
        };

        // If the playback stopped at the first song of the element with 0 progress then we need to play the next element
        if !playback.is_playing
            && let Some(prog) = playback.progress
            && prog.is_zero()
            && current_album.songs[0].spotify_id == track_id
        {
            let _ = self.event_sender.send(ConnectorEvent::AlbumEnd);
        }

        // If the playing song changed, send an event
        if self
            .current_track_id
            .as_ref()
            .is_none_or(|id| *id == track_id)
        {
            self.current_track_id = Some(track_id.clone());
            let _ = self
                .event_sender
                .send(ConnectorEvent::SongChange { track_id });
        }

        Ok(())
    }
}

#[async_trait::async_trait]
impl Connector for SpotifyConnector {
    async fn subscribe(&self) -> ConnectorStream {
        let receiver = self.event_sender.subscribe();

        Box::new(BroadcastStream::new(receiver).map_err(anyhow::Error::from))
    }

    async fn play_album(&self, album: &Album) -> anyhow::Result<()> {
        self.spotify_client
            .repeat(RepeatState::Off, None)
            .await
            .context("failed to disable repeat")?;
        self.spotify_client
            .shuffle(false, None)
            .await
            .context("failed to disable shuffle")?;

        let song_ids = album.songs.iter().map(|s| s.spotify_id.clone().into());

        self.spotify_client
            .start_uris_playback(song_ids, None, None, None)
            .await
            .context("failed to begin playback")
    }
}

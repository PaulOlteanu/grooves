use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, bail};
use futures_util::TryStreamExt;
use grooves_model::{Album, TrackId};
use rspotify::model::{FullTrack, Offset, PlayableItem, RepeatState};
use rspotify::prelude::OAuthClient;
use rspotify::{AuthCodeSpotify, Token};
use tokio::sync::broadcast;
use tokio::time::Instant;
use tokio_stream::wrappers::BroadcastStream;
use tokio_util::task::AbortOnDropHandle;
use tracing::{info, trace, warn};
use uuid::Uuid;

use crate::connector::{Connector, ConnectorEvent, ConnectorStream, MakeConnector};
use crate::spotify::SpotifyClients;

/// How long to wait for Spotify to report that playback we started has begun.
/// This must be shorter than the controller's playback timeout, so that if the user changes
/// the song before Spotify reports the one we started, the controller still hears about it in time.
const PLAYBACK_START_TIMEOUT: Duration = Duration::from_secs(6);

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
    monitor_state: Arc<Mutex<MonitorState>>,
    _monitor: AbortOnDropHandle<()>,
}

/// State shared between the connector and its monitor
#[derive(Default)]
struct MonitorState {
    current_album: Option<Album>,

    /// The last track the monitor saw playing
    current_track_id: Option<TrackId>,

    /// Set when we start playback. Spotify takes a moment to reflect it, so until Spotify
    /// reports this track playing, the monitor ignores what it sees as probably stale.
    awaiting: Option<AwaitingPlayback>,

    /// Whether the playback we last started has actually begun. Until it has, the album can't
    /// have ended, since Spotify sits paused on the first track when it fails to play an album,
    /// which looks the same as an album that finished.
    playback_started: bool,
}

struct AwaitingPlayback {
    track_id: TrackId,
    deadline: Instant,
}

impl SpotifyConnector {
    pub fn new(spotify_client: AuthCodeSpotify, user_id: i32) -> Self {
        let connector_id = Uuid::new_v4();

        let (event_sender, event_receiver) = broadcast::channel(64);

        let monitor_state = Arc::new(Mutex::new(MonitorState::default()));

        let monitor = SpotifyMonitor {
            connector_id,
            user_id,
            spotify_client: spotify_client.clone(),
            event_sender,
            state: Arc::clone(&monitor_state),
        };
        let monitor = tokio::spawn(monitor.run());
        let monitor = AbortOnDropHandle::new(monitor);

        Self {
            connector_id,
            spotify_client,
            event_receiver,
            monitor_state,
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
        // Cleared before the requests so the monitor can't report the previous album ending again
        // while they're in flight
        self.monitor_state.lock().unwrap().playback_started = false;

        self.spotify_client
            .repeat(RepeatState::Off, None)
            .await
            .context("failed to disable repeat")?;
        self.spotify_client
            .shuffle(false, None)
            .await
            .context("failed to disable shuffle")?;

        let start_track_id = match start_index {
            Some(index) => album
                .songs
                .get(index)
                .map(|s| &s.spotify_id)
                .or_else(|| album.original_songs.first()),

            None => album.original_songs.first(),
        };
        let offset = start_track_id.map(|id| Offset::Uri(id.uri()));

        self.spotify_client
            .start_context_playback(
                rspotify::model::AlbumId::from(album.spotify_id.clone()).into(),
                None,
                offset,
                None,
            )
            .await
            .context("failed to begin playback")?;

        let mut monitor_state = self.monitor_state.lock().unwrap();
        monitor_state.current_album = Some(album.clone());
        monitor_state.awaiting = start_track_id.map(|track_id| AwaitingPlayback {
            track_id: track_id.clone(),
            deadline: Instant::now() + PLAYBACK_START_TIMEOUT,
        });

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
    state: Arc<Mutex<MonitorState>>,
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

        let (track_id, song_changed, first_track_id, playback_started) = {
            let mut state = self.state.lock().unwrap();

            let Some(first_track_id) = state
                .current_album
                .as_ref()
                .map(|album| album.original_songs.first().cloned())
            else {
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

            if let Some(awaiting) = &state.awaiting {
                // Checking `is_playing` distinguishes the playback we started from a stale state
                // that's paused on the same track (e.g. when an album finishes and is replayed)
                let started = playback.is_playing && awaiting.track_id == track_id;
                let expired = Instant::now() >= awaiting.deadline;

                if !started && !expired {
                    return Ok(());
                }

                state.awaiting = None;

                if started {
                    trace!("playback started");
                    state.playback_started = true;
                } else if !playback.is_playing {
                    info!("playback didn't start in time");
                    drop(state);

                    let _ = self.event_sender.send(ConnectorEvent::PlaybackFailed);
                    return Ok(());
                } else {
                    // Something else is playing (e.g. the user changed the song), so playback works
                    info!("playback didn't start in time, resuming normal monitoring");
                    state.playback_started = true;
                }

                // Reset the current track so that a `SongChange` is always sent, even if the
                // track is the same as before, so the controller knows playback started
                state.current_track_id = None;
            }

            let song_changed = state
                .current_track_id
                .as_ref()
                .is_none_or(|id| *id != track_id);
            if song_changed {
                state.current_track_id = Some(track_id.clone());
            }

            (track_id, song_changed, first_track_id, state.playback_started)
        };

        // If the playing song changed, send an event
        if song_changed {
            trace!("song changed");

            let _ = self.event_sender.send(ConnectorEvent::SongChange {
                track_id: track_id.clone(),
            });
        }

        // If the playback stopped at the first song of the album with 0 progress,
        // then we consider the album finished. When an album finishes Spotify returns to
        // the first track of the album, so this must check the original songs.
        if playback_started
            && !playback.is_playing
            && let Some(prog) = playback.progress
            && prog.is_zero()
            && first_track_id.is_some_and(|id| id == track_id)
        {
            trace!("album finished");

            let _ = self.event_sender.send(ConnectorEvent::AlbumEnd);
        }

        Ok(())
    }
}

use std::pin::Pin;
use std::time::Duration;

use anyhow::Context;
use futures_util::StreamExt;
use grooves_model::{Album, AlbumId, Playlist, Song, TrackId};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, watch};
use tokio::time::Sleep;
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::connector::{Connector, ConnectorEvent};
use crate::registry::ControllerRegistry;

mod command;
mod handle;

pub use command::Command;
pub use handle::ControllerHandle;

const PLAYBACK_TIMEOUT_DURATION: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlaybackInfo {
    pub image_url: String,
    pub song_name: String,
    pub album_name: String,
    pub artists: String,
    pub playlist_id: i32,
    pub album_spotify_id: AlbumId,
    pub song_spotify_id: TrackId,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ControllerState {
    device_id: Option<String>,
    playlist: Playlist,

    /// A list of indices into playlist albums
    /// if order = [2, 0, 1], that corresponds to playing the 2nd then 0th then 1st albums in the playlist
    order: Vec<usize>,

    /// An index into order
    /// if order = [2, 0, 1] and current = 1, we're currently playing the 0th album in the playlist
    current_album_index: usize,

    /// The index of the current song in the album
    current_song_index: usize,

    /// How many albums in a row failed to start playing
    consecutive_failures: usize,
}

impl ControllerState {
    fn current_album(&self) -> &Album {
        let index = self.order[self.current_album_index];
        &self.playlist.albums[index]
    }

    fn current_song(&self) -> &Song {
        let index = self.order[self.current_album_index];
        let album = &self.playlist.albums[index];
        &album.songs[self.current_song_index]
    }

    fn increment_current(&mut self) {
        self.current_album_index = (self.current_album_index + 1) % self.order.len();
        self.current_song_index = 0;
    }

    fn decrement_current(&mut self) {
        if self.current_album_index == 0 {
            self.current_album_index = self.order.len() - 1;
        } else {
            self.current_album_index -= 1;
        }
        self.current_song_index = 0;
    }

    fn get_playback_info(&self) -> PlaybackInfo {
        let album = self.current_album();
        let song = self.current_song();

        PlaybackInfo {
            image_url: album.image_url.clone(),
            song_name: song.name.clone(),
            album_name: album.name.clone(),
            artists: song.artists.clone(),
            playlist_id: self.playlist.id,
            album_spotify_id: album.spotify_id.clone(),
            song_spotify_id: song.spotify_id.clone(),
        }
    }
}

pub struct Controller {
    controller_id: Uuid,
    user_id: i32,
    connector: Box<dyn Connector>,

    // This is used to remove ourselves from the registry when we close
    registry: ControllerRegistry,

    state_sender: watch::Sender<Option<PlaybackInfo>>,
    command_receiver: mpsc::UnboundedReceiver<Command>,
    playback_state: Option<ControllerState>,
    playback_timeout: Option<Pin<Box<Sleep>>>,
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.registry.remove_controller(self.user_id);
    }
}

/// A controller is responsible for watching playback on an aribitrary platform
/// via a provided connector, and changing the playback when necessary (e.g. when
/// an album finishes, the controller should play the next album).
impl Controller {
    pub fn new(
        user_id: i32,
        connector: Box<dyn Connector>,
        registry: ControllerRegistry,
        sender: watch::Sender<Option<PlaybackInfo>>,
        receiver: mpsc::UnboundedReceiver<Command>,
    ) -> Self {
        Self {
            controller_id: Uuid::new_v4(),
            user_id,
            connector,
            registry,
            state_sender: sender,
            command_receiver: receiver,
            playback_state: None,
            playback_timeout: None,
        }
    }

    pub fn id(&self) -> Uuid {
        self.controller_id
    }

    #[tracing::instrument(
        name = "Controller::run",
        skip(self),
        fields(
            controller_id = %self.controller_id,
            user_id = %self.user_id,
        )
    )]
    pub async fn run(mut self) {
        let mut event_stream = self.connector.subscribe().await;

        loop {
            tokio::select! {
                command = self.command_receiver.recv() => {
                    let Some(command) = command else {
                        info!("all command senders closed");
                        break;
                    };

                    // TODO: Add retries before exiting
                    // Actually I think the connector should be the one handling retries,
                    // and the controller should not worry about that at all
                    if let Err(error) = self.handle_command(command).await {
                        warn!(%error, "failed to handle command");
                        break;
                    }
                }

                connector_event = event_stream.next() => {
                    let Some(Ok(event)) = connector_event else {
                        info!("event stream ended");
                        break;
                    };

                    // TODO: Add retries before exiting
                    if let Err(error) = self.handle_event(event).await {
                        warn!(%error, "failed to handle event");
                        break;
                    }
                }

                _ = await_some_or_never(self.playback_timeout.as_mut()) => {
                    info!("playback timeout triggered");
                    break;
                }
            }
        }

        info!("controller exiting");
    }

    async fn handle_command(&mut self, command: Command) -> anyhow::Result<()> {
        info!(%command, "controller received command");

        match command {
            Command::Play {
                playlist,
                album_index,
                ..
            } => {
                if playlist.albums.is_empty() {
                    anyhow::bail!("cannot play an empty playlist");
                }

                let playable_albums: Vec<usize> = playlist
                    .albums
                    .iter()
                    .enumerate()
                    .filter_map(|(index, album)| {
                        if album.songs.is_empty() {
                            warn!(album = %album.name, "skipping album with no songs");
                            None
                        } else {
                            Some(index)
                        }
                    })
                    .collect();

                if playable_albums.is_empty() {
                    anyhow::bail!("cannot play a playlist with no songs");
                }

                if let Some(index) = album_index
                    && index >= playlist.albums.len()
                {
                    warn!(index, "album index out of range, ignoring it");
                }

                let new_state = ControllerState {
                    device_id: None,
                    order: generate_order(playable_albums, album_index),
                    playlist,
                    current_album_index: 0,
                    current_song_index: 0,
                    consecutive_failures: 0,
                };

                let playback_state = self.playback_state.insert(new_state);
                let album = playback_state.current_album();

                self.connector.play_album(album, None).await?;
                self.start_timeout();
            }

            Command::NextAlbum => {
                let playback_state = self
                    .playback_state
                    .as_mut()
                    .context("missing playback state")?;

                playback_state.increment_current();

                let album = playback_state.current_album();
                self.connector.play_album(album, None).await?;
                self.start_timeout();
            }

            Command::PrevAlbum => {
                let playback_state = self
                    .playback_state
                    .as_mut()
                    .context("missing playback state")?;

                playback_state.decrement_current();

                let album = playback_state.current_album();
                self.connector.play_album(album, None).await?;
                self.start_timeout();
            }
        }

        Ok(())
    }

    async fn handle_event(&mut self, event: ConnectorEvent) -> anyhow::Result<()> {
        debug!(?event, "controller received connector event");

        match event {
            ConnectorEvent::SongChange { track_id } => {
                let Some(playback_state) = self.playback_state.as_mut() else {
                    return Ok(());
                };

                let index_in_album = playback_state
                    .current_album()
                    .songs
                    .iter()
                    .position(|s| s.spotify_id == track_id);

                if let Some(idx) = index_in_album {
                    if idx != playback_state.current_song_index {
                        playback_state.current_song_index = idx;
                    }
                    playback_state.consecutive_failures = 0;

                    self.send_state();
                    self.cancel_timeout();
                } else {
                    if let Some(original_index) = playback_state
                        .current_album()
                        .original_songs
                        .iter()
                        .position(|id| *id == track_id)
                    {
                        info!("song changed to one that was removed from album, skipping it");

                        // Iterate over the remaining original_songs
                        // Once we find one that is in songs, we can begin playing the album from that song
                        // If we don't find any, we go to the next album
                        for remaining_original_song in
                            &playback_state.current_album().original_songs[original_index..]
                        {
                            if let Some(index) = playback_state
                                .current_album()
                                .songs
                                .iter()
                                .position(|s| s.spotify_id == *remaining_original_song)
                            {
                                self.connector
                                    .play_album(playback_state.current_album(), Some(index))
                                    .await?;
                                self.start_timeout();

                                return Ok(());
                            }
                        }

                        // There were no remaining songs in original_songs that are in songs,
                        // so we skip to the next album
                        self.play_next_album().await?;
                    } else {
                        info!("song changed to one not in album");
                        self.start_timeout();
                    }
                }
            }

            ConnectorEvent::AlbumEnd => self.play_next_album().await?,

            ConnectorEvent::PlaybackFailed => {
                let Some(playback_state) = self.playback_state.as_mut() else {
                    return Ok(());
                };

                playback_state.consecutive_failures += 1;
                warn!(
                    album = %playback_state.current_album().name,
                    "album failed to play, skipping it"
                );

                if playback_state.consecutive_failures >= playback_state.order.len() {
                    anyhow::bail!("no album in the playlist could be played");
                }

                // The timeout from the failed album would otherwise expire while waiting for the
                // next one to start
                self.cancel_timeout();
                self.play_next_album().await?;
            }

            ConnectorEvent::ConnectionFailed => {
                self.playback_state = None;
                let _ = self.state_sender.send(None);
                anyhow::bail!("connector reported repeated failures");
            }
        }

        Ok(())
    }

    fn start_timeout(&mut self) {
        if self.playback_timeout.is_some() {
            return;
        }

        debug!("beginning playback timeout");
        self.playback_timeout = Some(Box::pin(tokio::time::sleep(PLAYBACK_TIMEOUT_DURATION)));
    }

    fn cancel_timeout(&mut self) {
        if self.playback_timeout.take().is_some() {
            debug!("cancelled playback timeout");
        }
    }

    async fn play_next_album(&mut self) -> anyhow::Result<()> {
        let playback_state = self
            .playback_state
            .as_mut()
            .context("missing playback state")?;

        playback_state.increment_current();

        let album = playback_state.current_album();
        self.connector.play_album(album, None).await?;
        self.start_timeout();

        Ok(())
    }

    fn send_state(&self) {
        let Some(playback_state) = self.playback_state.as_ref() else {
            return;
        };

        let _ = self
            .state_sender
            .send(Some(playback_state.get_playback_info()));
    }
}

/// Shuffles the given album indices, moving `start_index` to the front if it's one of them
fn generate_order(mut indices: Vec<usize>, start_index: Option<usize>) -> Vec<usize> {
    indices.shuffle(&mut rand::rng());

    if let Some(start_index) = start_index
        && let Some(position) = indices.iter().position(|&i| i == start_index)
    {
        indices.swap(0, position);
    }

    indices
}

pub async fn await_some_or_never<T>(fut: Option<impl IntoFuture<Output = T>>) -> T {
    if let Some(fut) = fut {
        fut.await
    } else {
        std::future::pending::<T>().await
    }
}

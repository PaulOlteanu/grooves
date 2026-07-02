use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Context;
use futures_util::StreamExt;
use grooves_model::{Album, Playlist, Song};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, watch};
use tokio::time::Sleep;
use tracing::{info, warn};

use crate::connector::{Connector, ConnectorEvent};

mod command;
mod handle;

pub use command::Command;
pub use handle::ControllerHandle;

const PLAYBACK_TIMEOUT_DURATION: Duration = Duration::from_secs(10);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlaybackInfo {
    image_url: String,
    song_name: String,
    album_name: String,
    artists: String,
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
    current_album: usize,

    /// The index of the current song in the album
    current_song: usize,
}

impl ControllerState {
    fn get_current_album(&self) -> &Album {
        let index = self.order[self.current_album];
        &self.playlist.albums[index]
    }

    fn get_current_song(&self) -> &Song {
        let index = self.order[self.current_album];
        let album = &self.playlist.albums[index];
        &album.songs[self.current_song]
    }

    fn increment_current(&mut self) {
        self.current_album = (self.current_album + 1) % self.order.len();
        self.current_song = 0;
    }

    fn decrement_current(&mut self) {
        if self.current_album == 0 {
            self.current_album = self.order.len() - 1;
        } else {
            self.current_album -= 1;
        }
        self.current_song = 0;
    }

    fn get_playback_info(&self) -> PlaybackInfo {
        let album = self.get_current_album();
        let song = self.get_current_song();

        PlaybackInfo {
            image_url: song.image_url.clone(),
            song_name: song.name.clone(),
            album_name: album.name.clone(),
            artists: song.artists.clone(),
        }
    }
}

pub struct Controller {
    user_id: i32,
    connector: Box<dyn Connector>,

    // This is used to remove ourselves from the shared list of controllers when we close
    controllers: Arc<Mutex<HashMap<i32, ControllerHandle>>>,

    state_sender: watch::Sender<Option<PlaybackInfo>>,
    command_receiver: mpsc::UnboundedReceiver<Command>,
    playback_state: Option<ControllerState>,
    playback_timeout: Option<Pin<Box<Sleep>>>,
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.controllers.lock().unwrap().remove(&self.user_id);
    }
}

/// A controller is responsible for watching playback on an aribitrary platform
/// via a provided connector, and changing the playback when necessary (e.g. when
/// an album finishes, the controller should play the next album).
impl Controller {
    pub fn new(
        user_id: i32,
        connector: Box<dyn Connector>,
        controllers: Arc<Mutex<HashMap<i32, ControllerHandle>>>,
        sender: watch::Sender<Option<PlaybackInfo>>,
        receiver: mpsc::UnboundedReceiver<Command>,
    ) -> Self {
        Self {
            user_id,
            connector,
            controllers,
            state_sender: sender,
            command_receiver: receiver,
            playback_state: None,
            playback_timeout: None,
        }
    }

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
        match command {
            Command::Play {
                playlist,
                album_index,
                ..
            } => {
                let new_state = ControllerState {
                    device_id: None,
                    order: generate_order(playlist.albums.len(), album_index),
                    playlist,
                    current_album: 0,
                    current_song: 0,
                };

                self.playback_state = Some(new_state);
                let playback_state = self.playback_state.as_ref().unwrap();
                let album = playback_state.get_current_album();

                self.connector.play_album(album).await?;
                self.start_timeout();
            }

            Command::NextAlbum => {
                let playback_state = self
                    .playback_state
                    .as_mut()
                    .context("missing playback state")?;

                playback_state.increment_current();

                let album = playback_state.get_current_album();
                self.connector.play_album(album).await?;
                self.start_timeout();
            }

            Command::PrevAlbum => {
                let playback_state = self
                    .playback_state
                    .as_mut()
                    .context("missing playback state")?;

                playback_state.decrement_current();

                let album = playback_state.get_current_album();
                self.connector.play_album(album).await?;
                self.start_timeout();
            }
        }

        Ok(())
    }

    async fn handle_event(&mut self, event: ConnectorEvent) -> anyhow::Result<()> {
        match event {
            ConnectorEvent::SongChange { track_id } => {
                let Some(playback_state) = self.playback_state.as_mut() else {
                    return Ok(());
                };

                let index_in_album = playback_state
                    .get_current_album()
                    .songs
                    .iter()
                    .position(|s| s.spotify_id == track_id);

                if let Some(idx) = index_in_album
                    && idx != playback_state.current_song
                {
                    playback_state.current_song = idx;

                    self.send_state();
                    self.cancel_timeout();
                }
            }

            ConnectorEvent::AlbumEnd => {
                let playback_state = self
                    .playback_state
                    .as_mut()
                    .context("missing playback state")?;

                playback_state.increment_current();

                let album = playback_state.get_current_album();
                self.connector.play_album(album).await?;
                self.start_timeout();
            }
        }

        Ok(())
    }

    fn start_timeout(&mut self) {
        if self.playback_timeout.is_some() {
            return;
        }

        self.playback_timeout = Some(Box::pin(tokio::time::sleep(PLAYBACK_TIMEOUT_DURATION)));
    }

    fn cancel_timeout(&mut self) {
        self.playback_timeout = None;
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

fn generate_order(len: usize, start_index: Option<usize>) -> Vec<usize> {
    let mut nums: Vec<usize> = (0..len).collect();

    if let Some(start_index) = start_index {
        nums.remove(start_index);
        nums.shuffle(&mut rand::rng());
        nums.insert(0, start_index);
    } else {
        nums.shuffle(&mut rand::rng());
    }

    nums
}

pub async fn await_some_or_never<T>(fut: Option<impl IntoFuture<Output = T>>) -> T {
    if let Some(fut) = fut {
        fut.await
    } else {
        std::future::pending::<T>().await
    }
}

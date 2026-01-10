use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio::sync::{mpsc, watch};
use tokio_stream::wrappers::WatchStream;

use crate::connector::Connector;
use crate::controller::{Command, Controller, PlaybackInfo};

#[derive(Clone)]
pub struct ControllerHandle {
    command_sender: mpsc::UnboundedSender<Command>,
    playback_receiver: watch::Receiver<Option<PlaybackInfo>>,
}

impl ControllerHandle {
    pub fn new(
        user_id: i32,
        connector: Box<dyn Connector>,
        controllers: Arc<Mutex<HashMap<i32, ControllerHandle>>>,
    ) -> Self {
        let (command_sender, command_receiver) = mpsc::unbounded_channel();
        let (playback_sender, playback_receiver) = watch::channel(None);

        let controller = Controller::new(
            user_id,
            connector,
            controllers,
            playback_sender,
            command_receiver,
        );
        tokio::spawn(controller.run());

        Self {
            command_sender,
            playback_receiver,
        }
    }

    pub fn send_command(&self, command: Command) -> anyhow::Result<()> {
        self.command_sender.send(command)?;

        Ok(())
    }

    pub fn playback_stream(&self) -> WatchStream<Option<PlaybackInfo>> {
        WatchStream::new(self.playback_receiver.clone())
    }
}

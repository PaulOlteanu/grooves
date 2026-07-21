use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Mutex};

use tokio::sync::broadcast;

use crate::connector::{Connector, MakeConnector};
use crate::controller::ControllerHandle;

// TODO: Should probably move these to an `inner` behind 1 mutex so that we don't have to worry about lock ordering
// But for now, the order should always be controllers -> awaiting
#[derive(Clone, Default)]
pub struct ControllerRegistry {
    controllers: Arc<Mutex<HashMap<i32, ControllerHandle>>>,
    awaiting: Arc<Mutex<HashMap<i32, broadcast::Sender<ControllerHandle>>>>,
}

struct FutureControllerHandle {
    user_id: i32,
    awaiting: Arc<Mutex<HashMap<i32, broadcast::Sender<ControllerHandle>>>>,
    receiver: Option<broadcast::Receiver<ControllerHandle>>,
}

impl FutureControllerHandle {
    pub async fn recv(mut self) -> ControllerHandle {
        self.receiver.as_mut().unwrap().recv().await.unwrap()
    }
}

impl Drop for FutureControllerHandle {
    fn drop(&mut self) {
        // Drop our receiver
        self.receiver.take();

        // After dropping our receiver, if there's no other receivers then remove the sender
        let mut awaiting = self.awaiting.lock().unwrap();
        if let Some(sender) = awaiting.get(&self.user_id)
            && sender.receiver_count() == 0
        {
            awaiting.remove(&self.user_id);
        }
    }
}

impl ControllerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_controller(&self, user_id: i32) -> Option<ControllerHandle> {
        let controllers = self.controllers.lock().unwrap();

        controllers.get(&user_id).cloned()
    }

    pub async fn wait_for_controller(&self, user_id: i32) -> ControllerHandle {
        {
            let controllers = self.controllers.lock().unwrap();
            if let Some(controller_handle) = controllers.get(&user_id).cloned() {
                return controller_handle;
            }
        }

        let receiver = {
            let mut awaiting = self.awaiting.lock().unwrap();
            match awaiting.entry(user_id) {
                Entry::Occupied(sender) => sender.get().subscribe(),
                Entry::Vacant(slot) => {
                    let (sender, receiver) = broadcast::channel(1);

                    slot.insert(sender);

                    receiver
                }
            }
        };

        let future_controller_handle = FutureControllerHandle {
            user_id,
            awaiting: self.awaiting.clone(),
            receiver: Some(receiver),
        };

        future_controller_handle.recv().await
    }

    pub fn get_or_create_controller<T: Connector + 'static>(
        &self,
        user_id: i32,
        mut make_connector: impl MakeConnector<Connector = T>,
    ) -> ControllerHandle {
        let mut controllers = self.controllers.lock().unwrap();
        if let Some(controller_handle) = controllers.get(&user_id).cloned() {
            return controller_handle;
        }

        let connector = Box::new(make_connector.make_connector(user_id));

        let controller_handle = ControllerHandle::new(user_id, connector, self.controllers.clone());

        controllers.insert(user_id, controller_handle.clone());

        let mut awaiting = self.awaiting.lock().unwrap();
        if let Some(sender) = awaiting.remove(&user_id) {
            let _ = sender.send(controller_handle.clone());
        }

        controller_handle
    }

    // TODO: Do we need this
    // pub fn send_command(&self, user: User, command: Command) -> anyhow::Result<()> {
    //     if let Some(connection) = self.get_controller_connection(user.id) {
    //         Ok(connection.sender.send(command)?)
    //     } else if let Command::Play { .. } = command {
    //         if let Some(token) = user.token {
    //             let spotify_client = client_with_token(token);
    //             let connection = self.new_controller(user.id, spotify_client);
    //             Ok(connection.sender.send(command)?)
    //         } else {
    //             Err(anyhow!("no token"))
    //         }
    //     } else {
    //         Err(anyhow!(
    //             "no controller and command wasn't to begin playback"
    //         ))
    //     }
    // }
}

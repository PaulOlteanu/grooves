use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Mutex};

use tokio::sync::broadcast;

use crate::connector::{Connector, MakeConnector};
use crate::controller::ControllerHandle;

#[derive(Clone, Default)]
pub struct ControllerRegistry {
    inner: Arc<Mutex<RegistryInner>>,
}

#[derive(Default)]
struct RegistryInner {
    controllers: HashMap<i32, ControllerHandle>,
    awaiting: HashMap<i32, broadcast::Sender<ControllerHandle>>,
}

struct FutureControllerHandle {
    user_id: i32,
    registry: ControllerRegistry,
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
        let mut inner = self.registry.inner.lock().unwrap();
        if let Some(sender) = inner.awaiting.get(&self.user_id)
            && sender.receiver_count() == 0
        {
            inner.awaiting.remove(&self.user_id);
        }
    }
}

impl ControllerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_controller(&self, user_id: i32) -> Option<ControllerHandle> {
        let inner = self.inner.lock().unwrap();

        inner.controllers.get(&user_id).cloned()
    }

    pub async fn wait_for_controller(&self, user_id: i32) -> ControllerHandle {
        let receiver = {
            let mut inner = self.inner.lock().unwrap();
            if let Some(controller_handle) = inner.controllers.get(&user_id).cloned() {
                return controller_handle;
            }

            match inner.awaiting.entry(user_id) {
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
            registry: self.clone(),
            receiver: Some(receiver),
        };

        future_controller_handle.recv().await
    }

    pub fn get_or_create_controller<T: Connector + 'static>(
        &self,
        user_id: i32,
        mut make_connector: impl MakeConnector<Connector = T>,
    ) -> ControllerHandle {
        let mut inner = self.inner.lock().unwrap();
        if let Some(controller_handle) = inner.controllers.get(&user_id).cloned() {
            return controller_handle;
        }

        let connector = Box::new(make_connector.make_connector(user_id));

        let controller_handle = ControllerHandle::new(user_id, connector, self.clone());

        inner.controllers.insert(user_id, controller_handle.clone());

        if let Some(sender) = inner.awaiting.remove(&user_id) {
            let _ = sender.send(controller_handle.clone());
        }

        controller_handle
    }

    /// Called by a controller when it exits
    pub(crate) fn remove_controller(&self, user_id: i32) {
        self.inner.lock().unwrap().controllers.remove(&user_id);
    }
}

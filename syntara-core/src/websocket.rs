use axum::extract::ws::{Message, WebSocket};
use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;

#[async_trait::async_trait]
pub trait WebSocketHandler: Send + Sync + 'static {
    async fn on_connect(&self, socket_id: &str);
    async fn on_message(&self, socket_id: &str, message: String) -> Option<String>;
    async fn on_disconnect(&self, socket_id: &str);
}

#[derive(Clone)]
pub struct Channel {
    name: String,
    sender: broadcast::Sender<BroadcastMessage>,
    members: Arc<DashMap<String, ()>>,
}

#[derive(Clone, Debug)]
pub struct BroadcastMessage {
    pub sender_id: Option<String>,
    pub content: String,
    pub channel: String,
}

impl Channel {
    pub fn new(name: impl Into<String>, capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self {
            name: name.into(),
            sender,
            members: Arc::new(DashMap::new()),
        }
    }

    pub fn join(&self, socket_id: &str) {
        self.members.insert(socket_id.to_string(), ());
    }

    pub fn leave(&self, socket_id: &str) {
        self.members.remove(socket_id);
    }

    pub fn broadcast(&self, message: &str, sender_id: Option<&str>) {
        let _ = self.sender.send(BroadcastMessage {
            sender_id: sender_id.map(String::from),
            content: message.to_string(),
            channel: self.name.clone(),
        });
    }

    pub fn subscribe(&self) -> broadcast::Receiver<BroadcastMessage> {
        self.sender.subscribe()
    }

    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    pub fn has_member(&self, socket_id: &str) -> bool {
        self.members.contains_key(socket_id)
    }
}

pub struct WebSocketManager {
    channels: Arc<DashMap<String, Channel>>,
    default_capacity: usize,
}

impl WebSocketManager {
    pub fn new(default_capacity: usize) -> Self {
        Self {
            channels: Arc::new(DashMap::new()),
            default_capacity,
        }
    }

    pub fn create_channel(&self, name: &str) -> Channel {
        let channel = Channel::new(name, self.default_capacity);
        self.channels.insert(name.to_string(), channel.clone());
        channel
    }

    pub fn get_channel(&self, name: &str) -> Option<Channel> {
        self.channels.get(name).map(|c| c.value().clone())
    }

    pub fn remove_channel(&self, name: &str) {
        self.channels.remove(name);
    }

    pub fn channel_names(&self) -> Vec<String> {
        self.channels.iter().map(|c| c.key().clone()).collect()
    }

    pub async fn handle_socket(
        &self,
        socket: WebSocket,
        handler: Arc<dyn WebSocketHandler>,
    ) {
        use futures_util::{SinkExt, StreamExt};
        let socket_id = Uuid::new_v4().to_string();

        let (mut sender, mut receiver) = socket.split();

        handler.on_connect(&socket_id).await;

        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    if let Some(response) = handler.on_message(&socket_id, text.to_string()).await {
                        if sender.send(Message::Text(response.into())).await.is_err() {
                            break;
                        }
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }

        handler.on_disconnect(&socket_id).await;
    }
}

impl Default for WebSocketManager {
    fn default() -> Self {
        Self::new(1024)
    }
}

impl Clone for WebSocketManager {
    fn clone(&self) -> Self {
        Self {
            channels: self.channels.clone(),
            default_capacity: self.default_capacity,
        }
    }
}

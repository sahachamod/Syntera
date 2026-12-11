use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub trait Event: Send + Sync {
    fn name(&self) -> &str;
    fn payload(&self) -> Value;
}

#[async_trait::async_trait]
pub trait EventListener: Send + Sync + 'static {
    async fn handle(&self, event: &dyn Event);
}

type ListenerList = Vec<Arc<dyn EventListener>>;

pub struct EventDispatcher {
    listeners: Arc<RwLock<HashMap<String, ListenerList>>>,
}

impl EventDispatcher {
    pub fn new() -> Self {
        Self {
            listeners: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn register(
        &self,
        event_name: &str,
        listener: Arc<dyn EventListener>,
    ) {
        let mut map = self.listeners.write().await;
        map.entry(event_name.into()).or_default().push(listener);
    }

    pub async fn dispatch(&self, event: &(dyn Event + Send + Sync)) {
        let map = self.listeners.read().await;
        if let Some(listeners) = map.get(event.name()) {
            for listener in listeners {
                let listener = listener.clone();
                let name = event.name().to_string();
                let payload = event.payload();
                tokio::spawn(async move {
                    let wrapper = StoredEvent {
                        event_name: name,
                        event_payload: payload,
                    };
                    listener.handle(&wrapper).await;
                });
            }
        }
    }

    pub async fn dispatch_sync(&self, event: &(dyn Event + Send + Sync)) {
        let map = self.listeners.read().await;
        if let Some(listeners) = map.get(event.name()) {
            for listener in listeners {
                listener.handle(event).await;
            }
        }
    }

    pub async fn listener_count(&self, event_name: &str) -> usize {
        let map = self.listeners.read().await;
        map.get(event_name).map_or(0, |v| v.len())
    }

    pub async fn clear(&self, event_name: &str) {
        let mut map = self.listeners.write().await;
        map.remove(event_name);
    }
}

impl Default for EventDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for EventDispatcher {
    fn clone(&self) -> Self {
        Self {
            listeners: self.listeners.clone(),
        }
    }
}

struct StoredEvent {
    event_name: String,
    event_payload: Value,
}

impl Event for StoredEvent {
    fn name(&self) -> &str {
        &self.event_name
    }

    fn payload(&self) -> Value {
        self.event_payload.clone()
    }
}

pub struct SimpleEvent {
    name: String,
    payload: Value,
}

impl SimpleEvent {
    pub fn new(name: impl Into<String>, payload: Value) -> Self {
        Self {
            name: name.into(),
            payload,
        }
    }
}

impl Event for SimpleEvent {
    fn name(&self) -> &str {
        &self.name
    }

    fn payload(&self) -> Value {
        self.payload.clone()
    }
}

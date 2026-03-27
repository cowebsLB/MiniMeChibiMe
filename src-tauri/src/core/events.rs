use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::broadcast;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub timestamp: String,
    pub request_id: Option<String>,
    pub payload: Value,
}

impl AppEvent {
    pub fn new<T: Serialize>(event_type: impl Into<String>, request_id: Option<String>, payload: T) -> Self {
        Self {
            event_type: event_type.into(),
            timestamp: Utc::now().to_rfc3339(),
            request_id,
            payload: serde_json::to_value(payload).unwrap_or(Value::Null),
        }
    }
}

#[derive(Clone)]
pub struct EventBus {
    tx: broadcast::Sender<AppEvent>,
}

impl EventBus {
    pub fn new(buffer: usize) -> Self {
        let (tx, _) = broadcast::channel(buffer);
        Self { tx }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AppEvent> {
        self.tx.subscribe()
    }

    pub fn emit(&self, event: AppEvent) {
        let _ = self.tx.send(event);
    }
}

#[cfg(test)]
mod tests {
    use super::AppEvent;

    #[test]
    fn app_event_has_envelope_fields() {
        let event = AppEvent::new("chat_started", Some("req_1".to_string()), serde_json::json!({"message_id": "msg_1"}));
        assert_eq!(event.event_type, "chat_started");
        assert_eq!(event.request_id, Some("req_1".to_string()));
        assert!(event.timestamp.contains('T'));
        assert_eq!(event.payload["message_id"], "msg_1");
    }
}

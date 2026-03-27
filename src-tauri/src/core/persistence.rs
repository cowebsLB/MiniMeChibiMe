use std::{fs, path::{Path, PathBuf}};

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::core::{error::InternalError, types::AssistantReply};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StoredRole {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoredMessageStatus {
    Streaming,
    Complete,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredMessage {
    pub id: String,
    pub role: StoredRole,
    pub text: String,
    pub created_at: String,
    pub ocr_context_id: Option<String>,
    pub status: Option<StoredMessageStatus>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredConversation {
    pub id: String,
    pub created_at: String,
    pub updated_at: String,
    pub messages: Vec<StoredMessage>,
}

impl StoredConversation {
    pub fn new(id: impl Into<String>) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            id: id.into(),
            created_at: now.clone(),
            updated_at: now,
            messages: Vec::new(),
        }
    }

    pub fn push_user_message(&mut self, id: String, text: String, ocr_context_id: Option<String>) {
        self.messages.push(StoredMessage {
            id,
            role: StoredRole::User,
            text,
            created_at: Utc::now().to_rfc3339(),
            ocr_context_id,
            status: Some(StoredMessageStatus::Complete),
            error: None,
        });
        self.updated_at = Utc::now().to_rfc3339();
    }

    pub fn push_assistant_reply(&mut self, id: String, reply: &AssistantReply) {
        self.messages.push(StoredMessage {
            id,
            role: StoredRole::Assistant,
            text: reply.text.clone(),
            created_at: Utc::now().to_rfc3339(),
            ocr_context_id: None,
            status: Some(StoredMessageStatus::Complete),
            error: None,
        });
        self.updated_at = Utc::now().to_rfc3339();
    }
}

pub struct ConversationStore {
    path: PathBuf,
}

impl ConversationStore {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
        }
    }

    pub fn load_or_create(&self) -> Result<StoredConversation, InternalError> {
        if !self.path.exists() {
            return Ok(StoredConversation::new("default"));
        }
        let raw = fs::read_to_string(&self.path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn save(&self, conversation: &StoredConversation) -> Result<(), InternalError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&self.path, serde_json::to_string_pretty(conversation)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::ConversationStore;

    #[test]
    fn conversation_store_round_trip() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join("chat.json");
        let store = ConversationStore::new(path);

        let conversation = store.load_or_create().expect("load");
        store.save(&conversation).expect("save");

        let loaded = store.load_or_create().expect("reload");
        assert_eq!(loaded.id, "default");
    }
}

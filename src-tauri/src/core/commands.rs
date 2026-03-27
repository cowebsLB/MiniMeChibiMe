use serde::{Deserialize, Serialize};

use crate::core::{
    config::BrainConfig,
    error::AppError,
    state::RuntimeState,
    types::{AssistantReply, CaptureOcrRequest, ChatRequest, OcrResult},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelStatus {
    pub available: bool,
    pub loading: bool,
    pub reason: Option<String>,
    pub model_path: Option<String>,
    pub backend: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilitySnapshot {
    pub runtime: RuntimeState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfigSnapshot {
    pub version: u8,
    pub hotkey: String,
    pub model_path: String,
    pub backend: String,
    pub max_context_chars: usize,
    pub mock_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandContracts {
    pub invoke_chat: ChatRequest,
    pub capture_screen_ocr: CaptureOcrRequest,
    pub assistant_reply: AssistantReply,
    pub ocr_result: OcrResult,
    pub app_error: AppError,
    pub brain_config: BrainConfig,
}

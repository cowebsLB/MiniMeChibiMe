use serde::{Deserialize, Serialize};

use crate::core::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantReply {
    pub text: String,
    pub emotion: Option<String>,
    pub tokens_used: Option<u32>,
    pub latency_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrResult {
    pub ocr_id: String,
    pub text: String,
    pub source_display: String,
    pub captured_at: String,
    pub confidence: Option<f32>,
    pub duration_ms: Option<u64>,
    pub region: Option<Region>,
    pub clipped: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub request_id: String,
    pub message_id: String,
    pub message: String,
    pub attach_ocr_context: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureOcrRequest {
    pub request_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatStartedPayload {
    pub message_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatTokenPayload {
    pub message_id: String,
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatFinishedPayload {
    pub message_id: String,
    pub reply: AssistantReply,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatFailedPayload {
    pub message_id: String,
    pub error: AppError,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatCancelledPayload {
    pub message_id: String,
}

# Contracts

## Event Envelope
`AppEvent<TType, TPayload> = { type, timestamp, request_id?, payload }`

## IDs
- `request_id`: per command invocation.
- `message_id`: per chat turn.
- `ocr_id`: per OCR capture.

## Chat Events
- `chat_started`
- `chat_token`
- `chat_finished`
- `chat_failed`
- `chat_cancelled`

## Error Shape
`AppError { code, message, recoverable? }`

## OCR Shape
`OcrResult { ocr_id, text, source_display, captured_at, confidence?, duration_ms?, region?, clipped }`

## Tauri Commands
- `invoke_chat(request: ChatRequest) -> AssistantReply`
- `capture_screen_ocr(request: CaptureOcrRequest) -> OcrResult`
- `get_model_status() -> ModelStatus`
- `get_runtime_state() -> CapabilitySnapshot`
- `get_app_config() -> AppConfigSnapshot`
- `set_brain_config(config: BrainConfig) -> Ok/Error`

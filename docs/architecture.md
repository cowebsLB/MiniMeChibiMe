# Architecture

MMCM uses a backend-first layered architecture:
- `core/state`: app phase/task, capabilities, health.
- `core/events`: canonical envelope event bus.
- `core/model`: `llama.cpp` subprocess adapter and streaming.
- `core/brain`: prompt assembly, OCR context policy, fallback behavior.
- `core/vision`: capture, OCR extraction, postprocess pipeline.
- `core/persistence`: single conversation JSON store.
- `core/config`: versioned app config with validation.

Data flow:
1. UI submits `invoke_chat` with `request_id`/`message_id`.
2. Runtime cancels active inference if present and emits lifecycle events.
3. Brain composes prompt with optional OCR context.
4. Model streams tokens through event bus.
5. Final result is persisted and runtime returns to `ready`.
6. Rust runtime events are emitted to frontend over Tauri channel `mmcm://event`.

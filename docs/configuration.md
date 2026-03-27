# Configuration

Config file is versioned from day one.

## AppConfig
- `version: 1`
- `brain`: system prompt, temperature, max tokens.
- `model`: backend/runtime/model path/timeouts/context limits.
- `hotkey`: global OCR trigger text.
- `storage_path`: local conversation file path.

## Validation
- Reject unsupported `version`.
- Reject non-`llama.cpp` backend.
- Reject invalid token limits.

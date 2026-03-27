# Error Handling

Typed error codes are used end-to-end.

## Primary Codes
- `MODEL_NOT_FOUND`
- `MODEL_RUNTIME_MISSING`
- `OCR_UNAVAILABLE`
- `SCREEN_CAPTURE_DENIED`
- `HOTKEY_CONFLICT`
- `INVALID_CONFIG`
- `INFERENCE_FAILED`
- `INFERENCE_CANCELLED`
- `IO_FAILURE`

## Recovery Behavior
- Recoverable errors are surfaced with safe fallback reply behavior.
- Cancellation emits explicit cancellation events to keep state deterministic.

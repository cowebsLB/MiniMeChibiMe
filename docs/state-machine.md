# State Machine

## App Runtime
- `starting -> ready -> busy -> ready`
- Error path: any stage may transition to `error` with `last_error` set.

## Active Task
- `none`, `ocr`, `inference`

## Chat Lifecycle
1. `chat_started`
2. `chat_token` (0..n)
3. one terminal event: `chat_finished` or `chat_failed` or `chat_cancelled`

## OCR Context Lifecycle
- Created on OCR capture.
- Attached to next message when enabled.
- Consumed once unless pinned.

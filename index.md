# MiniMeChibiME (MMCM)

## Project Overview
MiniMeChibiME (MMCM) is a desktop companion that renders a chibi avatar, captures screen text with manual OCR, and replies through a local TinyLlama-first brain architecture.

## Features
- Backend-first architecture in Rust with deterministic runtime state transitions.
- Canonical event schema with streaming chat lifecycle events.
- Request/message/OCR correlation IDs for robust tracing.
- `llama.cpp` subprocess adapter with cancellation and timeout boundaries.
- OCR pipeline with `screen_capture -> ocr_engine -> ocr_postprocess` stages.
- Ephemeral OCR context attached to next chat message unless pinned.
- Local single-conversation persistence.

## Setup Instructions
1. Install Node.js 24+ and Rust 1.94+.
2. In project root: `npm install`.
3. Backend tests: `cargo test --manifest-path src-tauri/Cargo.toml`.
4. Frontend build: `npm run build`.

## Usage
- Launch frontend in dev: `npm run dev`.
- Use `Capture OCR (Fallback Button)` to prepare OCR context.
- Send a message to trigger chat flow and avatar state transitions.

## Tech Stack
- Frontend: React + TypeScript + Vite
- Backend: Rust + Tokio
- Runtime Model Adapter: `llama.cpp` (subprocess strategy)
- Data: local JSON config + local JSON conversation store

## Documentation
- [Architecture](docs/architecture.md)
- [Contracts](docs/contracts.md)
- [State Machine](docs/state-machine.md)
- [Configuration](docs/configuration.md)
- [Error Handling](docs/error-handling.md)
- [Features](docs/features.md)
- [Limitations](docs/limitations.md)
- [Future Improvements](docs/future-improvements.md)
- [Decisions](docs/decisions.md)
- [Changelog](docs/changelog.md)

# Changelog

## 2026-03-27 - Backend-First MMCM Foundation

### What Changed
- Bootstrapped MiniMeChibiME (MMCM) with React + TypeScript frontend and Rust backend.
- Implemented canonical backend contracts for events, commands, errors, and IDs.
- Added runtime state engine with phase/task, capabilities, and health modeling.
- Added `llama.cpp` subprocess model adapter scaffold with streaming + cancellation boundaries.
- Added OCR pipeline scaffold (`screen_capture -> ocr_engine -> ocr_postprocess`) with clipping metadata.
- Added local conversation persistence and versioned app configuration.
- Added Tauri command bindings and frontend bridge integration (native + browser fallback).
- Added settings/status panel and required project documentation set.

### Why
- Establish a stable backend contract and state foundation before deeper UI work.
- Reduce future integration risk by separating orchestration (`brain`) from inference execution (`model`).

### Impact
- Provides a production-structured baseline for continued MMCM iteration.
- Real platform integrations (native OCR/hotkey wiring, full Rust toolchain verification on Windows) remain ongoing.

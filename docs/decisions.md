# Key Decisions

1. Backend-first implementation
- Freeze contracts and state machine before broad UI work.

2. `brain` vs `model` split
- Brain manages intent and policy.
- Model adapter manages inference execution details.

3. `llama.cpp` subprocess for v1
- Faster implementation and model swap flexibility than embedding.

4. Canonical event envelope
- Uniform schema prevents event payload drift across subsystems.

5. Ephemeral OCR context default
- OCR attaches only to the next message unless explicitly pinned.

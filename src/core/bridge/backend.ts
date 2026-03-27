import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

import type {
  AssistantReply,
  AppConfigSnapshot,
  CaptureOcrRequest,
  ChatCancelledEvent,
  ChatFailedEvent,
  ChatFinishedEvent,
  ChatRequest,
  ChatStartedEvent,
  ChatTokenEvent,
  OcrResult,
  ModelStatus,
} from "../contracts/types";
import type { RuntimeState } from "../state/runtime";
import { frontendEventBus } from "../events/bus";

type KnownEvent =
  | ChatStartedEvent
  | ChatTokenEvent
  | ChatFinishedEvent
  | ChatFailedEvent
  | ChatCancelledEvent;

declare global {
  interface Window {
    __MINIME_BACKEND__?: {
      invokeChat: (request: ChatRequest) => Promise<AssistantReply>;
      captureScreenOcr: (request: CaptureOcrRequest) => Promise<OcrResult>;
      getRuntimeState: () => Promise<{ runtime: RuntimeState }>;
      getModelStatus?: () => Promise<ModelStatus>;
      getAppConfig?: () => Promise<AppConfigSnapshot>;
    };
    __TAURI_INTERNALS__?: unknown;
  }
}

const fallbackReply = async (request: ChatRequest): Promise<AssistantReply> => ({
  text: `Backend bridge unavailable. Mock reply for: ${request.message}`,
  latency_ms: 10,
});

const fallbackRuntimeState = (): { runtime: RuntimeState } => ({
  runtime: {
    phase: "ready",
    active_task: "none",
    capabilities: { model: "ok", ocr: "ok", hotkey: "conflict" },
    health: { model_available: true, ocr_available: true, hotkey_registered: false, last_error: null },
  },
});

const fallbackModelStatus = (): ModelStatus => ({
  available: true,
  loading: false,
  reason: undefined,
  model_path: "models/tinyllama.gguf",
  backend: "llama.cpp",
});

const fallbackAppConfig = (): AppConfigSnapshot => ({
  version: 1,
  hotkey: "Ctrl+Shift+O",
  model_path: "models/tinyllama.gguf",
  backend: "llama.cpp",
  max_context_chars: 4000,
  mock_mode: true,
});

const isTauriRuntime = () => typeof window !== "undefined" && !!window.__TAURI_INTERNALS__;

export const bridge = {
  isNative: isTauriRuntime,

  async startEventBridge(): Promise<UnlistenFn | null> {
    if (!isTauriRuntime()) return null;

    return listen<KnownEvent>("mmcm://event", (event) => {
      frontendEventBus.emit(event.payload);
    });
  },

  async invokeChat(request: ChatRequest) {
    if (window.__MINIME_BACKEND__) return window.__MINIME_BACKEND__.invokeChat(request);
    if (isTauriRuntime()) {
      return invoke<AssistantReply>("invoke_chat", { request });
    }
    return fallbackReply(request);
  },

  async captureScreenOcr(request: CaptureOcrRequest) {
    if (window.__MINIME_BACKEND__) return window.__MINIME_BACKEND__.captureScreenOcr(request);
    if (isTauriRuntime()) {
      return invoke<OcrResult>("capture_screen_ocr", { request });
    }
    return {
      ocr_id: `ocr_${crypto.randomUUID()}`,
      text: "Mock OCR text: Open settings panel",
      source_display: "full_screen",
      captured_at: new Date().toISOString(),
      clipped: false,
    };
  },

  async getRuntimeState() {
    if (window.__MINIME_BACKEND__) return window.__MINIME_BACKEND__.getRuntimeState();
    if (isTauriRuntime()) {
      return invoke<{ runtime: RuntimeState }>("get_runtime_state");
    }
    return fallbackRuntimeState();
  },

  async getModelStatus() {
    if (window.__MINIME_BACKEND__?.getModelStatus) return window.__MINIME_BACKEND__.getModelStatus();
    if (isTauriRuntime()) {
      return invoke<ModelStatus>("get_model_status");
    }
    return fallbackModelStatus();
  },

  async getAppConfig() {
    if (window.__MINIME_BACKEND__?.getAppConfig) return window.__MINIME_BACKEND__.getAppConfig();
    if (isTauriRuntime()) {
      return invoke<AppConfigSnapshot>("get_app_config");
    }
    return fallbackAppConfig();
  },
};

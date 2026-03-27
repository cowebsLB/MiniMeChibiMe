export type AppErrorCode =
  | "MODEL_NOT_FOUND"
  | "MODEL_RUNTIME_MISSING"
  | "OCR_UNAVAILABLE"
  | "SCREEN_CAPTURE_DENIED"
  | "HOTKEY_CONFLICT"
  | "INVALID_CONFIG"
  | "INFERENCE_FAILED"
  | "INFERENCE_CANCELLED"
  | "IO_FAILURE";

export type AppError = {
  code: AppErrorCode;
  message: string;
  recoverable?: boolean;
};

export type ModelStatus = {
  available: boolean;
  loading: boolean;
  reason?: string;
  model_path?: string;
  backend?: "llama.cpp" | string;
};

export type AppConfigSnapshot = {
  version: number;
  hotkey: string;
  model_path: string;
  backend: string;
  max_context_chars: number;
  mock_mode: boolean;
};

export type AssistantReply = {
  text: string;
  emotion?: string;
  tokens_used?: number;
  latency_ms: number;
};

export type OcrResult = {
  ocr_id: string;
  text: string;
  source_display: string;
  captured_at: string;
  confidence?: number;
  duration_ms?: number;
  region?: { x: number; y: number; width: number; height: number };
  clipped: boolean;
};

export type ChatRequest = {
  request_id: string;
  message_id: string;
  message: string;
  attach_ocr_context: boolean;
};

export type CaptureOcrRequest = {
  request_id: string;
};

export type AppEvent<TType extends string, TPayload> = {
  type: TType;
  timestamp: string;
  request_id?: string;
  payload: TPayload;
};

export type ChatStartedEvent = AppEvent<"chat_started", { message_id: string }>;
export type ChatTokenEvent = AppEvent<"chat_token", { message_id: string; token: string }>;
export type ChatFinishedEvent = AppEvent<"chat_finished", { message_id: string; reply: AssistantReply }>;
export type ChatFailedEvent = AppEvent<"chat_failed", { message_id: string; error: AppError }>;
export type ChatCancelledEvent = AppEvent<"chat_cancelled", { message_id: string }>;

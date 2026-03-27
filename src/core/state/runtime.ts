export type AppPhase = "starting" | "ready" | "busy" | "error";
export type ActiveTask = "none" | "ocr" | "inference";

export type CapabilityState =
  | "ok"
  | "missing"
  | "invalid_config"
  | "unavailable"
  | "permission_required"
  | "conflict";

export type Capabilities = {
  model: CapabilityState;
  ocr: CapabilityState;
  hotkey: CapabilityState;
};

export type HealthStatus = {
  model_available: boolean;
  ocr_available: boolean;
  hotkey_registered: boolean;
  last_error?: string | null;
};

export type RuntimeState = {
  phase: AppPhase;
  active_task: ActiveTask;
  capabilities: Capabilities;
  health: HealthStatus;
};

export const defaultRuntimeState: RuntimeState = {
  phase: "starting",
  active_task: "none",
  capabilities: { model: "missing", ocr: "unavailable", hotkey: "unavailable" },
  health: {
    model_available: false,
    ocr_available: false,
    hotkey_registered: false,
    last_error: null,
  },
};

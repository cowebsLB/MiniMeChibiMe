use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AppPhase {
    Starting,
    Ready,
    Busy,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActiveTask {
    None,
    Ocr,
    Inference,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityState {
    Ok,
    Missing,
    InvalidConfig,
    Unavailable,
    PermissionRequired,
    Conflict,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capabilities {
    pub model: CapabilityState,
    pub ocr: CapabilityState,
    pub hotkey: CapabilityState,
}

impl Default for Capabilities {
    fn default() -> Self {
        Self {
            model: CapabilityState::Missing,
            ocr: CapabilityState::Unavailable,
            hotkey: CapabilityState::Unavailable,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthStatus {
    pub model_available: bool,
    pub ocr_available: bool,
    pub hotkey_registered: bool,
    pub last_error: Option<String>,
}

impl Default for HealthStatus {
    fn default() -> Self {
        Self {
            model_available: false,
            ocr_available: false,
            hotkey_registered: false,
            last_error: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeState {
    pub phase: AppPhase,
    pub active_task: ActiveTask,
    pub capabilities: Capabilities,
    pub health: HealthStatus,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            phase: AppPhase::Starting,
            active_task: ActiveTask::None,
            capabilities: Capabilities::default(),
            health: HealthStatus::default(),
        }
    }
}

impl RuntimeState {
    pub fn transition_to_ready(&mut self) {
        self.phase = AppPhase::Ready;
        self.active_task = ActiveTask::None;
    }

    pub fn set_busy(&mut self, task: ActiveTask) {
        self.phase = AppPhase::Busy;
        self.active_task = task;
    }

    pub fn set_error(&mut self, message: impl Into<String>) {
        self.phase = AppPhase::Error;
        self.active_task = ActiveTask::None;
        self.health.last_error = Some(message.into());
    }
}

#[cfg(test)]
mod tests {
    use super::{ActiveTask, AppPhase, RuntimeState};

    #[test]
    fn transitions_are_deterministic() {
        let mut state = RuntimeState::default();
        assert_eq!(state.phase, AppPhase::Starting);
        state.transition_to_ready();
        assert_eq!(state.phase, AppPhase::Ready);
        state.set_busy(ActiveTask::Inference);
        assert_eq!(state.phase, AppPhase::Busy);
        assert_eq!(state.active_task, ActiveTask::Inference);
        state.set_error("boom");
        assert_eq!(state.phase, AppPhase::Error);
    }
}

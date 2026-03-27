use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppErrorCode, InternalError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainConfig {
    pub system_prompt: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    pub backend: String,
    pub runtime_path: String,
    pub model_path: String,
    pub startup_timeout_ms: u64,
    pub generation_timeout_ms: u64,
    pub graceful_terminate_timeout_ms: u64,
    pub max_context_chars: usize,
    pub mock_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: u8,
    pub brain: BrainConfig,
    pub model: ModelConfig,
    pub hotkey: String,
    pub storage_path: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            brain: BrainConfig {
                system_prompt: "You are miniME, a concise desktop companion.".to_string(),
                temperature: 0.6,
                max_tokens: 256,
            },
            model: ModelConfig {
                backend: "llama.cpp".to_string(),
                runtime_path: "llama-cli".to_string(),
                model_path: "models/tinyllama.gguf".to_string(),
                startup_timeout_ms: 10_000,
                generation_timeout_ms: 45_000,
                graceful_terminate_timeout_ms: 3_000,
                max_context_chars: 4_000,
                mock_mode: true,
            },
            hotkey: "Ctrl+Shift+O".to_string(),
            storage_path: Some("data/chat_history.json".to_string()),
        }
    }
}

impl AppConfig {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.version != 1 {
            return Err(AppError::new(
                AppErrorCode::InvalidConfig,
                format!("unsupported config version {}", self.version),
                false,
            ));
        }
        if self.brain.max_tokens == 0 {
            return Err(AppError::new(
                AppErrorCode::InvalidConfig,
                "brain.max_tokens must be greater than 0",
                false,
            ));
        }
        if self.model.backend != "llama.cpp" {
            return Err(AppError::new(
                AppErrorCode::InvalidConfig,
                "model.backend must be llama.cpp",
                false,
            ));
        }
        Ok(())
    }

    pub fn load_or_default(path: &Path) -> Result<Self, AppError> {
        if !path.exists() {
            return Ok(Self::default());
        }

        let raw = fs::read_to_string(path).map_err(|e| {
            AppError::new(AppErrorCode::IoFailure, format!("failed to read config: {e}"), true)
        })?;
        let config: AppConfig = serde_json::from_str(&raw).map_err(|e| {
            AppError::new(
                AppErrorCode::InvalidConfig,
                format!("invalid config json: {e}"),
                false,
            )
        })?;
        config.validate()?;
        Ok(config)
    }

    pub fn save(&self, path: &Path) -> Result<(), InternalError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::AppConfig;

    #[test]
    fn config_version_must_be_one() {
        let mut config = AppConfig::default();
        config.version = 2;
        let result = config.validate();
        assert!(result.is_err());
    }
}

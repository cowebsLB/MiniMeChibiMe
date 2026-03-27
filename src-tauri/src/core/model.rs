use std::{path::Path, process::Stdio, time::Instant};

use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
    sync::oneshot,
    time::{sleep, timeout, Duration},
};

use crate::core::{
    config::ModelConfig,
    error::{AppError, AppErrorCode},
    types::AssistantReply,
};

pub struct LlamaCppAdapter {
    pub config: ModelConfig,
}

impl LlamaCppAdapter {
    pub fn new(config: ModelConfig) -> Self {
        Self { config }
    }

    pub fn validate(&self) -> Result<(), AppError> {
        if self.config.backend != "llama.cpp" {
            return Err(AppError::new(
                AppErrorCode::InvalidConfig,
                "Only llama.cpp backend is supported",
                false,
            ));
        }

        if !self.config.mock_mode && !Path::new(&self.config.model_path).exists() {
            return Err(AppError::new(
                AppErrorCode::ModelNotFound,
                format!("Model not found: {}", self.config.model_path),
                true,
            ));
        }

        Ok(())
    }

    pub async fn generate_stream<F>(
        &self,
        prompt: &str,
        mut on_token: F,
        mut cancel_rx: oneshot::Receiver<()>,
    ) -> Result<AssistantReply, AppError>
    where
        F: FnMut(String) + Send,
    {
        self.validate()?;
        let started = Instant::now();

        if self.config.mock_mode {
            let synthetic = format!("Simulated reply for: {}", prompt);
            let mut full = String::new();
            for token in synthetic.split_whitespace() {
                tokio::select! {
                    _ = &mut cancel_rx => {
                        return Err(AppError::new(AppErrorCode::InferenceCancelled, "Inference cancelled", true));
                    }
                    _ = sleep(Duration::from_millis(20)) => {
                        let piece = format!("{} ", token);
                        on_token(piece.clone());
                        full.push_str(&piece);
                    }
                }
            }

            return Ok(AssistantReply {
                text: full.trim().to_string(),
                emotion: Some("neutral".to_string()),
                tokens_used: Some(full.split_whitespace().count() as u32),
                latency_ms: started.elapsed().as_millis() as u64,
            });
        }

        let mut cmd = Command::new(&self.config.runtime_path);
        cmd.arg("-m")
            .arg(&self.config.model_path)
            .arg("-p")
            .arg(prompt)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = timeout(Duration::from_millis(self.config.startup_timeout_ms), cmd.spawn())
            .await
            .map_err(|_| AppError::new(AppErrorCode::InferenceFailed, "Model startup timeout", true))
            .and_then(|res| {
                res.map_err(|e| {
                    AppError::new(
                        AppErrorCode::ModelRuntimeMissing,
                        format!("Failed to spawn runtime: {e}"),
                        true,
                    )
                })
            })?;

        let stdout = child.stdout.take().ok_or_else(|| {
            AppError::new(
                AppErrorCode::InferenceFailed,
                "Model process has no stdout",
                true,
            )
        })?;

        let mut lines = BufReader::new(stdout).lines();
        let mut full = String::new();

        loop {
            tokio::select! {
                _ = &mut cancel_rx => {
                    let _ = child.start_kill();
                    return Err(AppError::new(AppErrorCode::InferenceCancelled, "Inference cancelled", true));
                }
                next_line = timeout(Duration::from_millis(self.config.generation_timeout_ms), lines.next_line()) => {
                    match next_line {
                        Ok(Ok(Some(line))) => {
                            on_token(format!("{}\n", line));
                            full.push_str(&line);
                            full.push('\n');
                        }
                        Ok(Ok(None)) => break,
                        Ok(Err(e)) => {
                            return Err(AppError::new(AppErrorCode::InferenceFailed, format!("stream read failed: {e}"), true));
                        }
                        Err(_) => {
                            let _ = timeout(Duration::from_millis(self.config.graceful_terminate_timeout_ms), child.kill()).await;
                            return Err(AppError::new(AppErrorCode::InferenceFailed, "Inference timeout", true));
                        }
                    }
                }
            }
        }

        Ok(AssistantReply {
            text: full.trim().to_string(),
            emotion: Some("neutral".to_string()),
            tokens_used: Some(full.split_whitespace().count() as u32),
            latency_ms: started.elapsed().as_millis() as u64,
        })
    }
}

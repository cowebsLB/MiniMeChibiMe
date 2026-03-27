use std::{path::PathBuf, sync::Arc};

use tokio::sync::{oneshot, Mutex};

use crate::core::{
    brain::{build_prompt, deterministic_fallback, OcrContext, OcrContextStore},
    commands::{AppConfigSnapshot, CapabilitySnapshot, ModelStatus},
    config::{AppConfig, BrainConfig},
    error::{AppError, AppErrorCode},
    events::{AppEvent, EventBus},
    model::LlamaCppAdapter,
    persistence::{ConversationStore, StoredConversation},
    state::{ActiveTask, AppPhase, CapabilityState, RuntimeState},
    types::{
        AssistantReply, CaptureOcrRequest, ChatCancelledPayload, ChatFailedPayload, ChatFinishedPayload,
        ChatRequest, ChatStartedPayload, ChatTokenPayload, OcrResult,
    },
    vision::OcrPipeline,
};

pub struct AppRuntime {
    config: Arc<Mutex<AppConfig>>,
    state: Arc<Mutex<RuntimeState>>,
    event_bus: EventBus,
    ocr_context: Arc<Mutex<OcrContextStore>>,
    adapter: Arc<Mutex<LlamaCppAdapter>>,
    ocr_pipeline: OcrPipeline,
    conversation: Arc<Mutex<StoredConversation>>,
    conversation_store: ConversationStore,
    cancel_inference: Arc<Mutex<Option<oneshot::Sender<()>>>>,
}

impl AppRuntime {
    pub async fn new_default() -> Self {
        let config_path = PathBuf::from("config/app.json");
        let config = AppConfig::load_or_default(&config_path).unwrap_or_else(|_| AppConfig::default());
        let storage_path = config
            .storage_path
            .clone()
            .unwrap_or_else(|| "data/chat_history.json".to_string());
        let conversation_store = ConversationStore::new(storage_path);
        let conversation = conversation_store
            .load_or_create()
            .unwrap_or_else(|_| StoredConversation::new("default"));
        let mut state = RuntimeState::default();

        state.capabilities.model = if config.model.mock_mode || PathBuf::from(&config.model.model_path).exists() {
            CapabilityState::Ok
        } else {
            CapabilityState::Missing
        };
        state.capabilities.ocr = CapabilityState::Ok;
        state.capabilities.hotkey = CapabilityState::Conflict;
        state.health.model_available = matches!(state.capabilities.model, CapabilityState::Ok);
        state.health.ocr_available = true;
        state.health.hotkey_registered = false;
        state.phase = AppPhase::Ready;

        Self {
            adapter: Arc::new(Mutex::new(LlamaCppAdapter::new(config.model.clone()))),
            ocr_pipeline: OcrPipeline::new(config.model.max_context_chars),
            config: Arc::new(Mutex::new(config)),
            state: Arc::new(Mutex::new(state)),
            event_bus: EventBus::new(256),
            ocr_context: Arc::new(Mutex::new(OcrContextStore::default())),
            conversation: Arc::new(Mutex::new(conversation)),
            conversation_store,
            cancel_inference: Arc::new(Mutex::new(None)),
        }
    }

    pub fn event_bus(&self) -> EventBus {
        self.event_bus.clone()
    }

    pub async fn get_capabilities(&self) -> crate::core::state::Capabilities {
        self.state.lock().await.capabilities.clone()
    }

    async fn cancel_active_inference(&self, request_id: String, message_id: String) {
        if let Some(cancel) = self.cancel_inference.lock().await.take() {
            let _ = cancel.send(());
            self.event_bus.emit(AppEvent::new(
                "chat_cancelled",
                Some(request_id),
                ChatCancelledPayload { message_id },
            ));
        }
    }

    fn persist_conversation(&self, conversation: &StoredConversation) {
        let _ = self.conversation_store.save(conversation);
    }
}

impl AppRuntime {
    pub async fn invoke_chat(&self, request: ChatRequest) -> Result<AssistantReply, AppError> {
        self.cancel_active_inference(request.request_id.clone(), request.message_id.clone())
            .await;

        {
            let mut state = self.state.lock().await;
            state.set_busy(ActiveTask::Inference);
        }

        self.event_bus.emit(AppEvent::new(
            "chat_started",
            Some(request.request_id.clone()),
            ChatStartedPayload {
                message_id: request.message_id.clone(),
            },
        ));

        let context = {
            self.ocr_context
                .lock()
                .await
                .take_for_next_message(request.attach_ocr_context)
        };

        let config = self.config.lock().await.clone();
        let prompt = build_prompt(&config.brain, &request.message, context.as_ref());
        let (cancel_tx, cancel_rx) = oneshot::channel();
        {
            let mut guard = self.cancel_inference.lock().await;
            *guard = Some(cancel_tx);
        }

        {
            let mut conversation = self.conversation.lock().await;
            conversation.push_user_message(
                request.message_id.clone(),
                request.message.clone(),
                context.as_ref().map(|c| c.ocr_id.clone()),
            );
            self.persist_conversation(&conversation);
        }

        let adapter = self.adapter.lock().await;
        let result = adapter
            .generate_stream(
                &prompt,
                |token| {
                    self.event_bus.emit(AppEvent::new(
                        "chat_token",
                        Some(request.request_id.clone()),
                        ChatTokenPayload {
                            message_id: request.message_id.clone(),
                            token,
                        },
                    ));
                },
                cancel_rx,
            )
            .await;
        drop(adapter);

        let mut state = self.state.lock().await;
        let reply = match result {
            Ok(reply) => {
                self.event_bus.emit(AppEvent::new(
                    "chat_finished",
                    Some(request.request_id.clone()),
                    ChatFinishedPayload {
                        message_id: request.message_id.clone(),
                        reply: reply.clone(),
                    },
                ));
                let mut conversation = self.conversation.lock().await;
                conversation.push_assistant_reply(request.message_id.clone(), &reply);
                self.persist_conversation(&conversation);
                state.transition_to_ready();
                reply
            }
            Err(err) if err.code == AppErrorCode::InferenceCancelled => {
                state.transition_to_ready();
                return Err(err);
            }
            Err(err) => {
                state.set_error(err.message.clone());
                self.event_bus.emit(AppEvent::new(
                    "chat_failed",
                    Some(request.request_id.clone()),
                    ChatFailedPayload {
                        message_id: request.message_id.clone(),
                        error: err.clone(),
                    },
                ));
                let fallback_text = deterministic_fallback(&request.message, context.is_some());
                AssistantReply {
                    text: fallback_text,
                    emotion: Some("uncertain".to_string()),
                    tokens_used: None,
                    latency_ms: 0,
                }
            }
        };

        Ok(reply)
    }

    pub async fn capture_screen_ocr(&self, _request: CaptureOcrRequest) -> Result<OcrResult, AppError> {
        {
            let mut state = self.state.lock().await;
            state.set_busy(ActiveTask::Ocr);
        }

        let result = self.ocr_pipeline.capture_screen_ocr();
        {
            let mut state = self.state.lock().await;
            state.transition_to_ready();
        }

        let ocr = result?;
        self.ocr_context.lock().await.set(OcrContext {
            ocr_id: ocr.ocr_id.clone(),
            text: ocr.text.clone(),
            pinned: false,
        });
        Ok(ocr)
    }

    pub async fn get_model_status(&self) -> ModelStatus {
        let state = self.state.lock().await;
        let config = self.config.lock().await;
        ModelStatus {
            available: state.health.model_available,
            loading: false,
            reason: state.health.last_error.clone(),
            model_path: Some(config.model.model_path.clone()),
            backend: Some(config.model.backend.clone()),
        }
    }

    pub async fn set_brain_config(&self, config: BrainConfig) -> Result<(), AppError> {
        if config.max_tokens == 0 {
            return Err(AppError::new(
                AppErrorCode::InvalidConfig,
                "max_tokens must be > 0",
                false,
            ));
        }
        self.config.lock().await.brain = config;
        Ok(())
    }

    pub async fn get_runtime_state(&self) -> CapabilitySnapshot {
        CapabilitySnapshot {
            runtime: self.state.lock().await.clone(),
        }
    }

    pub async fn get_app_config(&self) -> AppConfigSnapshot {
        let cfg = self.config.lock().await;
        AppConfigSnapshot {
            version: cfg.version,
            hotkey: cfg.hotkey.clone(),
            model_path: cfg.model.model_path.clone(),
            backend: cfg.model.backend.clone(),
            max_context_chars: cfg.model.max_context_chars,
            mock_mode: cfg.model.mock_mode,
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::time::{timeout, Duration};

    use crate::core::{ids, types::ChatRequest};

    use super::AppRuntime;

    #[tokio::test]
    async fn overlapping_chat_requests_emit_cancellation() {
        let runtime = AppRuntime::new_default().await;
        let mut rx = runtime.event_bus().subscribe();

        let req1 = ChatRequest {
            request_id: ids::new_request_id(),
            message_id: ids::new_message_id(),
            message: "first".to_string(),
            attach_ocr_context: false,
        };
        let req2 = ChatRequest {
            request_id: ids::new_request_id(),
            message_id: ids::new_message_id(),
            message: "second".to_string(),
            attach_ocr_context: false,
        };

        let fut1 = runtime.invoke_chat(req1);
        let fut2 = runtime.invoke_chat(req2);
        let _ = tokio::join!(fut1, fut2);

        let mut found_cancelled = false;
        for _ in 0..20 {
            if let Ok(Ok(event)) = timeout(Duration::from_millis(20), rx.recv()).await {
                if event.event_type == "chat_cancelled" {
                    found_cancelled = true;
                    break;
                }
            }
        }

        assert!(found_cancelled);
    }
}

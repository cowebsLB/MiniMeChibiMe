use std::sync::Arc;

use tauri::{async_runtime, Emitter, State};

use crate::{
    core::{
        app::AppRuntime,
        config::BrainConfig,
        error::AppError,
        types::{AssistantReply, CaptureOcrRequest, ChatRequest, OcrResult},
    },
    AppRuntime as RuntimeAlias,
};

pub struct RuntimeStateHandle {
    pub runtime: Arc<RuntimeAlias>,
}

#[tauri::command]
pub async fn invoke_chat(
    state: State<'_, RuntimeStateHandle>,
    request: ChatRequest,
) -> Result<AssistantReply, AppError> {
    state.runtime.invoke_chat(request).await
}

#[tauri::command]
pub async fn capture_screen_ocr(
    state: State<'_, RuntimeStateHandle>,
    request: CaptureOcrRequest,
) -> Result<OcrResult, AppError> {
    state.runtime.capture_screen_ocr(request).await
}

#[tauri::command]
pub async fn get_model_status(
    state: State<'_, RuntimeStateHandle>,
) -> Result<crate::core::commands::ModelStatus, AppError> {
    Ok(state.runtime.get_model_status().await)
}

#[tauri::command]
pub async fn get_runtime_state(
    state: State<'_, RuntimeStateHandle>,
) -> Result<crate::core::commands::CapabilitySnapshot, AppError> {
    Ok(state.runtime.get_runtime_state().await)
}

#[tauri::command]
pub async fn get_app_config(
    state: State<'_, RuntimeStateHandle>,
) -> Result<crate::core::commands::AppConfigSnapshot, AppError> {
    Ok(state.runtime.get_app_config().await)
}

#[tauri::command]
pub async fn set_brain_config(
    state: State<'_, RuntimeStateHandle>,
    config: BrainConfig,
) -> Result<(), AppError> {
    state.runtime.set_brain_config(config).await
}

pub fn run_tauri() {
    let runtime = async_runtime::block_on(AppRuntime::new_default());
    let runtime = Arc::new(runtime);

    tauri::Builder::default()
        .manage(RuntimeStateHandle {
            runtime: Arc::clone(&runtime),
        })
        .setup(|app| {
            let app_handle = app.handle().clone();
            let rt = Arc::clone(&runtime);

            async_runtime::spawn(async move {
                let mut rx = rt.event_bus().subscribe();
                while let Ok(event) = rx.recv().await {
                    let _ = app_handle.emit("mmcm://event", &event);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            invoke_chat,
            capture_screen_ocr,
            get_model_status,
            get_runtime_state,
            get_app_config,
            set_brain_config
        ])
        .run(tauri::generate_context!())
        .expect("failed to run MiniMeChibiME");
}

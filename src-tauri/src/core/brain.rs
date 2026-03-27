use serde::{Deserialize, Serialize};

use crate::core::config::BrainConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OcrContext {
    pub ocr_id: String,
    pub text: String,
    pub pinned: bool,
}

#[derive(Debug, Default)]
pub struct OcrContextStore {
    pending: Option<OcrContext>,
}

impl OcrContextStore {
    pub fn set(&mut self, context: OcrContext) {
        self.pending = Some(context);
    }

    pub fn clear(&mut self) {
        self.pending = None;
    }

    pub fn take_for_next_message(&mut self, attach: bool) -> Option<OcrContext> {
        if !attach {
            return None;
        }
        match &self.pending {
            Some(ctx) if ctx.pinned => self.pending.clone(),
            Some(_) => self.pending.take(),
            None => None,
        }
    }
}

pub fn build_prompt(config: &BrainConfig, user_message: &str, ocr_context: Option<&OcrContext>) -> String {
    let mut prompt = format!("System:\n{}\n\nUser:\n{}", config.system_prompt, user_message);
    if let Some(ctx) = ocr_context {
        prompt.push_str("\n\nOCR Context (attached to this message):\n");
        prompt.push_str(&ctx.text);
    }
    prompt
}

pub fn deterministic_fallback(user_message: &str, has_ocr_context: bool) -> String {
    let scope = if has_ocr_context {
        "I can only infer from the captured screen text and your message"
    } else {
        "I only have your message right now"
    };

    format!(
        "{scope}. I may be uncertain. Based on what I can see: {}",
        user_message.trim()
    )
}

#[cfg(test)]
mod tests {
    use super::{build_prompt, OcrContext, OcrContextStore};
    use crate::core::config::AppConfig;

    #[test]
    fn ephemeral_ocr_context_is_consumed_once() {
        let mut store = OcrContextStore::default();
        store.set(OcrContext {
            ocr_id: "ocr_1".to_string(),
            text: "hello".to_string(),
            pinned: false,
        });
        assert!(store.take_for_next_message(true).is_some());
        assert!(store.take_for_next_message(true).is_none());
    }

    #[test]
    fn prompt_includes_ocr_section_when_attached() {
        let cfg = AppConfig::default();
        let ctx = OcrContext {
            ocr_id: "ocr_1".to_string(),
            text: "settings page".to_string(),
            pinned: false,
        };
        let prompt = build_prompt(&cfg.brain, "what is this", Some(&ctx));
        assert!(prompt.contains("OCR Context"));
    }
}

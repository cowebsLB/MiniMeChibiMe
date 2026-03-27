use std::time::Instant;

use chrono::Utc;

use crate::core::{
    error::{AppError, AppErrorCode},
    ids,
    types::OcrResult,
};

pub struct OcrPipeline {
    pub max_chars: usize,
}

impl OcrPipeline {
    pub fn new(max_chars: usize) -> Self {
        Self { max_chars }
    }

    pub fn capture_screen(&self) -> Result<Vec<u8>, AppError> {
        Ok(vec![1, 2, 3])
    }

    pub fn run_ocr(&self, _image: &[u8]) -> Result<String, AppError> {
        Ok("Simulated OCR text from current screen.\n\nExtra line.\n".to_string())
    }

    pub fn postprocess(&self, raw: &str) -> (String, bool) {
        let mut cleaned = raw
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        if cleaned.is_empty() {
            cleaned = "No readable text detected.".to_string();
        }

        let clipped = cleaned.chars().count() > self.max_chars;
        if clipped {
            cleaned = cleaned.chars().take(self.max_chars).collect();
        }

        (cleaned, clipped)
    }

    pub fn capture_screen_ocr(&self) -> Result<OcrResult, AppError> {
        let start = Instant::now();
        let image = self.capture_screen()?;
        let raw = self.run_ocr(&image)?;
        let (text, clipped) = self.postprocess(&raw);

        if text.trim().is_empty() {
            return Err(AppError::new(
                AppErrorCode::OcrUnavailable,
                "OCR returned empty text",
                true,
            ));
        }

        Ok(OcrResult {
            ocr_id: ids::new_ocr_id(),
            text,
            source_display: "full_screen".to_string(),
            captured_at: Utc::now().to_rfc3339(),
            confidence: None,
            duration_ms: Some(start.elapsed().as_millis() as u64),
            region: None,
            clipped,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::OcrPipeline;

    #[test]
    fn postprocess_clips_large_ocr_text() {
        let pipeline = OcrPipeline::new(10);
        let (text, clipped) = pipeline.postprocess("line1\n\nline2\nline3");
        assert!(clipped);
        assert_eq!(text.chars().count(), 10);
    }
}

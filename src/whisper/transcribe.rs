use anyhow::Result;
use crate::whisper::model::WhisperModel;
use serde::{Deserialize, Serialize};

pub struct Transcriber {
    model: WhisperModel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionResult {
    pub text: String,
    pub segments: Vec<Segment>,
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segment {
    pub id: usize,
    pub start: f64,
    pub end: f64,
    pub text: String,
    pub no_speech_prob: f64,
}

impl Transcriber {
    pub fn new(model: WhisperModel) -> Self {
        Self { model }
    }

    pub async fn transcribe(&self, audio_data: &[u8], language: Option<&str>, threads: Option<usize>) -> Result<TranscriptionResult> {
        let threads_str = threads.map(|t| t.to_string());
        let transcription = self.model.inner().transcribe_audio(
            audio_data.to_vec(),
            false,
            false,
            threads_str.as_deref(),
            language,
            None,
        )
        .map_err(|e| anyhow::anyhow!("Failed to transcribe audio: {:?}", e))?;

        let text = transcription.as_text().to_string();

        let segments: Vec<Segment> = Vec::new();

        Ok(TranscriptionResult {
            text,
            segments,
            language: language.map(|s| s.to_string()),
        })
    }
}

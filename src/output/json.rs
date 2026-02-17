use crate::whisper::transcribe::TranscriptionResult;
use anyhow::{Context, Result};

pub fn format_json(result: &TranscriptionResult) -> Result<String> {
    let json = serde_json::to_string_pretty(result).context("Failed to serialize to JSON")?;

    Ok(json)
}

pub mod json;
pub mod srt;
pub mod text;

use crate::whisper::transcribe::TranscriptionResult;
use anyhow::{Context, Result};
use std::path::PathBuf;

pub fn format_output(
    result: &TranscriptionResult,
    format: &str,
    output_path: Option<&PathBuf>,
) -> Result<()> {
    let formatted = match format.to_lowercase().as_str() {
        "json" => json::format_json(result)?,
        "srt" => srt::format_srt(result)?,
        _ => text::format_text(result)?,
    };

    match output_path {
        Some(path) => {
            std::fs::write(path, formatted).context("Failed to write output file")?;
            println!("Output written to: {}", path.display());
        }
        None => {
            println!("\n{}", formatted);
        }
    }

    Ok(())
}

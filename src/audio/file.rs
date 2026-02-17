use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub async fn read_audio_file(path: &Path) -> Result<Vec<u8>> {
    let data = fs::read(path)
        .with_context(|| format!("Failed to read audio file: {}", path.display()))?;
    
    Ok(data)
}

#[allow(dead_code)]
pub fn is_supported_audio_file(path: &Path) -> bool {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("mp3") | Some("wav") | Some("ogg") | Some("flac") | Some("m4a") | Some("aac") => true,
        _ => false,
    }
}

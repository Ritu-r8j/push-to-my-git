use crate::whisper::transcribe::TranscriptionResult;
use anyhow::Result;

pub fn format_text(result: &TranscriptionResult) -> Result<String> {
    let mut output = String::new();

    if let Some(lang) = &result.language {
        output.push_str(&format!("Language: {}\n\n", lang));
    }

    output.push_str(&result.text);

    Ok(output)
}

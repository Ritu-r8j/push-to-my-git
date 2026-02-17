use crate::whisper::transcribe::TranscriptionResult;
use anyhow::Result;

pub fn format_srt(result: &TranscriptionResult) -> Result<String> {
    if result.segments.is_empty() {
        Ok(format!(
            "1\n00:00:00,000 --> 00:00:30,000\n{}\n",
            result.text
        ))
    } else {
        let mut srt = String::new();

        for (i, segment) in result.segments.iter().enumerate() {
            let start = format_timestamp(segment.start);
            let end = format_timestamp(segment.end);

            srt.push_str(&format!(
                "{}\n{} --> {}\n{}\n\n",
                i + 1,
                start,
                end,
                segment.text.trim()
            ));
        }

        Ok(srt)
    }
}

fn format_timestamp(seconds: f64) -> String {
    let hours = (seconds / 3600.0) as i32;
    let minutes = ((seconds % 3600.0) / 60.0) as i32;
    let secs = (seconds % 60.0) as i32;
    let millis = ((seconds * 1000.0) % 1000.0) as i32;

    format!("{:02}:{:02}:{:02},{:03}", hours, minutes, secs, millis)
}

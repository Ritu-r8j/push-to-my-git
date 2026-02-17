use crate::audio;
use crate::keyboard;
use crate::keyboard::VirtualKeyboard;
use crate::whisper::{model::WhisperModel, transcribe::Transcriber};
use anyhow::Result;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Idle,
    Loading,
    Recording,
    Transcribing,
    Error(String),
}

pub struct AppState {
    pub status: Status,
    pub text: String,
    #[allow(dead_code)]
    #[allow(dead_code)]
    pub audio_level: f32, // 0.0 to 1.0 (for visualization)
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            status: Status::Loading,
            text: "Initializing...".to_string(),
            audio_level: 0.0,
        }
    }
}

pub async fn start_background_service(
    state: Arc<Mutex<AppState>>,
    key_name: String,
    model_name: String,
    lang: Option<String>,
    threads: usize,
) -> Result<()> {
    // 1. Initialize Keyboard
    let key = keyboard::key_name_to_key(&key_name)?;
    
    // 2. Load Model
    {
        let mut s = state.lock().unwrap();
        s.text = format!("Loading Whisper model ({})", model_name);
        s.status = Status::Loading;
    }
    
    let whisper_model = WhisperModel::new(&model_name).await;
    let whisper_model = match whisper_model {
        Ok(m) => m,
        Err(e) => {
            let mut s = state.lock().unwrap();
            s.status = Status::Error(format!("Model load failed: {}", e));
            s.text = "Error loading model".to_string();
            return Err(e);
        }
    };

    let transcriber = Transcriber::new(whisper_model);
    
    // 3. Initialize Virtual Keyboard
    let vk = VirtualKeyboard::new();
    // Allow failure?
    if let Err(e) = &vk {
         let mut s = state.lock().unwrap();
         s.status = Status::Error(format!("Virtual Keyboard failed: {}", e));
    }
    let mut vk = vk.ok(); // Optional

    {
        let mut s = state.lock().unwrap();
        s.text = format!("Ready. Hold {} to speak", key_name);
        s.status = Status::Idle;
    }

    loop {
        // Wait for key press
        // Since capture_key is blocking (evdev), we might block the async executor if not careful.
        // But here we are in a spawned task, so it's okay as long as we yield.
        // Actually capture_key uses blocking read on file descriptor. 
        // Ideally we use async evdev but our impl is sync.
        // We'll wrap it in spawn_blocking if needed, but let's try direct call first.
        
        match keyboard::capture_key(key) {
            Ok((was_pressed, _)) => {
                if was_pressed {
                    // --- RECORDING START ---
                    {
                        let mut s = state.lock().unwrap();
                        s.status = Status::Recording;
                        s.text = "Listening...".to_string();
                    }

                    // Record audio (async)
                    let audio_result = audio::capture::record_audio_until(async {
                        let _ = keyboard::wait_for_key_release(key).await;
                        // Add a small buffer delay to catch the end of speech
                        tokio::time::sleep(Duration::from_millis(300)).await;
                    }).await;

                    match audio_result {
                        Ok(audio_data) => {
                            // --- TRANSCRIBING START ---
                            {
                                let mut s = state.lock().unwrap();
                                s.status = Status::Transcribing;
                                s.text = "Transcribing...".to_string();
                            }

                            match transcriber.transcribe(&audio_data, lang.as_deref(), Some(threads)).await {
                                Ok(result) => {
                                    // --- SUCCESS ---
                                    {
                                        let mut s = state.lock().unwrap();
                                        s.status = Status::Idle;
                                        s.text = result.text.clone();
                                    }
                                    
                                    // Type text
                                    if let Some(vk) = &mut vk {
                                        if let Err(e) = vk.type_text(&result.text) {
                                            eprintln!("Typing error: {}", e);
                                        }
                                    }
                                }
                                Err(e) => {
                                    let mut s = state.lock().unwrap();
                                    s.status = Status::Error(e.to_string());
                                    s.text = "Transcription Failed".to_string();
                                }
                            }
                        }
                        Err(e) => {
                             let mut s = state.lock().unwrap();
                             s.status = Status::Error(e.to_string());
                             s.text = "Recording Failed".to_string();
                        }
                    }
                    
                    // Reset text after delay? Or keep it until next press?
                    // Let's keep it visible so user can read what was typed.
                }
            }
            Err(e) => {
                eprintln!("Key capture error: {}", e);
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
        // Yield to let other tasks run
        tokio::task::yield_now().await;
    }
}

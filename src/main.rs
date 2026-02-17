use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod audio;
mod keyboard;
mod output;
mod whisper;
mod ui;
mod service;

use whisper::model::WhisperModel;
use whisper::transcribe::Transcriber;

#[derive(Parser)]
#[command(name = "whisperflow")]
#[command(about = "Local Whisper-based voice-to-text transcription tool", long_about = None)]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Record {
        #[arg(short, long, default_value = "base")]
        model: String,
        #[arg(short, long)]
        lang: Option<String>,
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(short, long, default_value = "text")]
        format: String,
    },
    File {
        #[arg(short, long)]
        file: PathBuf,
        #[arg(short, long, default_value = "base")]
        model: String,
        #[arg(short, long)]
        lang: Option<String>,
        #[arg(short, long)]
        output: Option<PathBuf>,
        #[arg(short, long, default_value = "text")]
        format: String,
    },
    Download {
        #[arg(short, long, default_value = "base")]
        model: String,
    },
    Hold {
        #[arg(short, long, default_value = "rightshift")]
        key: String,
        #[arg(short, long, default_value = "base")]
        model: String,
        #[arg(short, long)]
        lang: Option<String>,
        #[arg(short, long, default_value = "2")]
        threads: usize,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    
    tracing::subscriber::set_global_default(subscriber)
        .expect("setting default subscriber failed");
    
    let cli = Cli::parse();
    
    match cli.command {
        Some(Commands::Record { model, lang, output, format }) => {
            handle_record(model, lang, output, format).await
        }
        Some(Commands::File { file, model, lang, output, format }) => {
            handle_file(file, model, lang, output, format).await
        }
        Some(Commands::Download { model }) => {
            handle_download(model).await
        }
        Some(Commands::Hold { key, model, lang, threads }) => {
            handle_hold(key, model, lang, threads).await
        }
        None => {
            info!("No command specified. Use --help for usage information.");
            Ok(())
        }
    }
}

async fn handle_record(
    model: String,
    lang: Option<String>,
    output: Option<PathBuf>,
    format: String,
) -> Result<()> {
    let model_name = model;
    
    info!("Loading Whisper model: {}", model_name);
    let whisper_model = WhisperModel::new(&model_name)
        .await
        .context("Failed to load Whisper model")?;
    
    info!("Starting audio recording...");
    let audio_data = audio::capture::record_audio()
        .await
        .context("Failed to capture audio")?;
    
    info!("Transcribing audio...");
    let transcriber = Transcriber::new(whisper_model);
    let result = transcriber.transcribe(&audio_data, lang.as_deref(), None)
        .await
        .context("Failed to transcribe audio")?;
    
    output::format_output(&result, &format, output.as_ref())
        .context("Failed to format output")?;
    
    Ok(())
}

async fn handle_file(
    file: PathBuf,
    model: String,
    lang: Option<String>,
    output: Option<PathBuf>,
    format: String,
) -> Result<()> {
    let model_name = model;
    
    info!("Loading Whisper model: {}", model_name);
    let whisper_model = WhisperModel::new(&model_name)
        .await
        .context("Failed to load Whisper model")?;
    
    info!("Reading audio file: {}", file.display());
    let audio_data = audio::file::read_audio_file(&file)
        .await
        .context("Failed to read audio file")?;
    
    info!("Transcribing audio...");
    let transcriber = Transcriber::new(whisper_model);
    let result = transcriber.transcribe(&audio_data, lang.as_deref(), None)
        .await
        .context("Failed to transcribe audio")?;
    
    output::format_output(&result, &format, output.as_ref())
        .context("Failed to format output")?;
    
    Ok(())
}

async fn handle_download(model_name: String) -> Result<()> {
    info!("Downloading Whisper model: {}", model_name);
    
    let whisper_model = WhisperModel::new(&model_name)
        .await
        .context("Failed to download Whisper model")?;
    
    info!("Model downloaded successfully!");
    info!("Model path: {:?}", whisper_model.model_path());
    
    Ok(())
}

/// When running under sudo, root has no access to the user's PulseAudio/PipeWire
/// session. Detect SUDO_UID and set PULSE_SERVER + XDG_RUNTIME_DIR so ALSA can
/// reach the invoking user's audio daemon.
fn setup_audio_for_sudo() {
    if let Ok(sudo_uid) = std::env::var("SUDO_UID") {
        let runtime_dir = format!("/run/user/{}", sudo_uid);
        let pulse_server = format!("unix:{}/pulse/native", runtime_dir);

        // Always overwrite to ensure we point to the user's session, not root's
        std::env::set_var("PULSE_SERVER", &pulse_server);
        info!("Forcing PULSE_SERVER={} for sudo audio access", pulse_server);

        std::env::set_var("XDG_RUNTIME_DIR", &runtime_dir);
        info!("Forcing XDG_RUNTIME_DIR={} for sudo audio access", runtime_dir);
    }
}

/// Configure Display/Wayland/X11 environment for sudo so clipboard/enigo work
fn setup_display_for_sudo() {
    if let Ok(sudo_uid) = std::env::var("SUDO_UID") {
        let runtime_dir = format!("/run/user/{}", sudo_uid);
        
        // 1. Try Wayland (Fedora default)
        // Look for wayland-0, wayland-1, etc in runtime dir
        for i in 0..=5 {
            let socket_name = format!("wayland-{}", i);
            let socket_path = std::path::Path::new(&runtime_dir).join(&socket_name);
            if socket_path.exists() {
                std::env::set_var("WAYLAND_DISPLAY", &socket_name);
                std::env::set_var("XDG_RUNTIME_DIR", &runtime_dir); // Ensure this is set
                info!("Found and set WAYLAND_DISPLAY={} for sudo GUI access", socket_name);
                break;
            }
        }

        // 2. Try X11 (fallback or if Wayland not found)
        if std::env::var("DISPLAY").is_err() {
            std::env::set_var("DISPLAY", ":0");
            info!("Defaulting DISPLAY=:0 for sudo GUI access");
            
            if let Ok(user) = std::env::var("SUDO_USER") {
                let xauth = format!("/home/{}/.Xauthority", user);
                if std::path::Path::new(&xauth).exists() {
                    std::env::set_var("XAUTHORITY", &xauth);
                    info!("Set XAUTHORITY={} for sudo GUI access", xauth);
                }
            }
        }
    }
}

async fn handle_hold(
    key_name: String,
    model: String,
    lang: Option<String>,
    threads: usize,
) -> Result<()> {
    keyboard::check_root_permissions()?;
    setup_audio_for_sudo();
    setup_display_for_sudo();
    
    let state = std::sync::Arc::new(std::sync::Mutex::new(service::AppState::default()));

    // Spawn background service (transcription loop)
    let state_bg = state.clone();
    let key_bg = key_name.clone();
    let model_bg = model.clone();
    let lang_bg = lang.clone();
    let threads_bg = threads;
    
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
            
        rt.block_on(async {
            if let Err(e) = service::start_background_service(state_bg, key_bg, model_bg, lang_bg, threads_bg).await {
                eprintln!("Background service error: {}", e);
            }
        });
    });
    
    // Launch GUI Overlay
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_decorations(false) // Borderless
            .with_transparent(true) // Transparent background
            .with_always_on_top() // Always on top
            .with_inner_size([320.0, 100.0])
            .with_resizable(false)
            .with_mouse_passthrough(false), // Allow interaction
        ..Default::default()
    };
    
    eframe::run_native(
        "LinFlow",
        options,
        Box::new(move |cc| Ok(Box::new(ui::app::LinFlowApp::new(cc, state)))),
    )
    .map_err(|e| anyhow::anyhow!("GUI Error: {}", e))?;
    
    Ok(())
}

use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Host, SampleFormat, Stream, StreamConfig};
use std::future::Future;
use std::sync::{Arc, Mutex};

fn get_alsa_host() -> Host {
    cpal::default_host()
}

fn find_microphone_device(host: &Host) -> Device {
    let devices_result = host.input_devices();
    if devices_result.is_err() {
        return host.default_input_device()
            .expect("No input device found");
    }

    let devices = devices_result.unwrap();

    for device in devices {
        let name = device.name()
            .unwrap_or_else(|_| "unknown".to_string());

        if name.contains("Mic") || name.contains("mic") {
            println!("Found microphone: {}", name);
            return device;
        }
    }

    host.default_input_device()
        .expect("No input device found")
}

/// Record audio until the given stop signal future completes.
/// Returns the captured audio as WAV-encoded bytes.
pub async fn record_audio_until<F: Future>(stop_signal: F) -> Result<Vec<u8>> {
    let host = get_alsa_host();

    let device = find_microphone_device(&host);

    println!("Using input device: {}", device.name()?);

    let config = device
        .default_input_config()
        .context("Failed to get default input config")?;

    println!("Audio config: {:?}Hz, {} channels", config.sample_rate(), config.channels());

    let sample_rate = config.sample_rate().0;
    let channels = config.channels();
    let sample_format = config.sample_format();

    let audio_data = Arc::new(Mutex::new(Vec::new()));
    let audio_data_clone = Arc::clone(&audio_data);

    let stream = match sample_format {
        SampleFormat::F32 => build_stream::<f32>(&device, &config.into(), audio_data_clone)?,
        SampleFormat::I16 => build_stream::<i16>(&device, &config.into(), audio_data_clone)?,
        SampleFormat::U16 => build_stream::<u16>(&device, &config.into(), audio_data_clone)?,
        _ => anyhow::bail!("Unsupported sample format"),
    };

    stream.play()?;

    stop_signal.await;

    drop(stream);

    let raw_pcm = audio_data.lock().unwrap();
    let wav = encode_wav(&raw_pcm, sample_rate, channels, sample_format)?;
    Ok(wav)
}

/// Record audio until Ctrl+C is pressed.
pub async fn record_audio() -> Result<Vec<u8>> {
    println!("Recording... Press Ctrl+C to stop");
    record_audio_until(async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await
}

fn build_stream<T>(
    device: &Device,
    config: &StreamConfig,
    audio_data: Arc<Mutex<Vec<u8>>>,
) -> Result<Stream>
where
    T: cpal::Sample + cpal::SizedSample + 'static,
{
    let err_fn = |err| eprintln!("an error occurred on stream: {}", err);

    let stream = device.build_input_stream(
        config,
        move |data: &[T], _: &_| {
            let mut buffer = audio_data.lock().unwrap();
            for sample in data {
                let bytes = unsafe {
                    std::slice::from_raw_parts(
                        sample as *const T as *const u8,
                        std::mem::size_of::<T>()
                    )
                };
                buffer.extend_from_slice(bytes);
            }
        },
        err_fn,
        None,
    )?;

    Ok(stream)
}

/// Wraps raw PCM sample bytes in a WAV container so audio decoders (audrey/rodio)
/// can correctly interpret the data.
fn encode_wav(raw_pcm: &[u8], sample_rate: u32, channels: u16, format: SampleFormat) -> Result<Vec<u8>> {
    let (bits_per_sample, audio_format): (u16, u16) = match format {
        SampleFormat::F32 => (32, 3), // IEEE float
        SampleFormat::I16 => (16, 1), // PCM integer
        SampleFormat::U16 => (16, 1), // PCM integer
        _ => anyhow::bail!("Unsupported sample format for WAV encoding"),
    };

    let block_align = channels * bits_per_sample / 8;
    let byte_rate = sample_rate * block_align as u32;
    let data_size = raw_pcm.len() as u32;
    let file_size = 36 + data_size; // total file size minus 8 bytes for RIFF header

    let mut wav = Vec::with_capacity(44 + raw_pcm.len());

    // RIFF header
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&file_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");

    // fmt sub-chunk
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // sub-chunk size (PCM = 16)
    wav.extend_from_slice(&audio_format.to_le_bytes());
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&bits_per_sample.to_le_bytes());

    // data sub-chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    wav.extend_from_slice(raw_pcm);

    Ok(wav)
}

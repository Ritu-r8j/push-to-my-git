# whisperflow

Local Whisper-based voice-to-text transcription tool for Linux.

## Features

- **100% Local**: No cloud API calls, complete privacy
- **Hold-to-Speak Mode**: Hold a key to speak, release to transcribe - text copied to clipboard automatically!
- **Multiple Input Methods**: Microphone recording or audio file transcription
- **Multiple Output Formats**: Plain text, JSON, or SRT subtitles
- **Model Selection**: Choose from tiny, base, small, medium, or large Whisper models
- **Fast & Lightweight**: Uses smallest Whisper models by default for quick transcription

## Installation

### From Source

```bash
# Clone repository
git clone https://github.com/yourusername/whisperflow.git
cd whisperflow

# Build and install
cargo install --path .
```

### Fedora Installation

```bash
# Run the install script
sudo ./install-fedora.sh

# Then build
cd /home/ritu/whisperflow
source $HOME/.cargo/env
cargo build --release
```

### From AUR (Arch Linux)

```bash
yay -S whisperflow-git
# or
paru -S whisperflow-git
```

## Requirements

### System Dependencies

#### Arch Linux
```bash
sudo pacman -S vulkan-headers vulkan-tools shaderc alsa-lib
```

#### Fedora
```bash
sudo dnf install alsa-lib-devel pulseaudio-libs-devel vulkan-loader-devel vulkan-tools shaderc-devel
```

#### Ubuntu/Debian
```bash
sudo apt install libvulkan-dev vulkan-tools glslc libshaderc-dev libasound2-dev
```

#### macOS
```bash
brew install vulkan-headers
```

### Hold-to-Speak Permissions

The hold-to-speak mode requires access to input devices. You have two options:

**Option 1: Run with sudo**
```bash
sudo ./target/release/whisperflow hold
```

**Option 2: Add your user to the input group (recommended)**
```bash
sudo usermod -aG input $USER
# Then log out and log back in
```

### From AUR (Arch Linux)

```bash
yay -S whisperflow-git
# or
paru -S whisperflow-git
```

## Requirements

### System Dependencies

#### Arch Linux
```bash
sudo pacman -S vulkan-headers vulkan-tools shaderc alsa-lib
```

#### Ubuntu/Debian
```bash
sudo apt install libvulkan-dev vulkan-tools glslc libshaderc-dev libasound2-dev
```

#### macOS
```bash
brew install vulkan-headers
```

## Usage

### Hold-to-Speak Mode (Recommended)

Hold a key to speak, release to transcribe - text automatically copied to clipboard!

```bash
# Hold Super/Mod key (default) to speak
sudo ./target/release/whisperflow hold

# Use a different key (super, f9-f12, ctrl, alt, shift)
sudo ./target/release/whisperflow hold --key f12

# With specific model and language
sudo ./target/release/whisperflow hold --model tiny --lang en
```

**How it works:**
1. Press and HOLD the selected key to start recording
2. Speak while holding the key
3. RELEASE the key to transcribe
4. Text is automatically copied to your clipboard!

### Record and Transcribe Live Audio

```bash
# Record from microphone (press Ctrl+C to stop)
whisperflow record

# Use a specific model
whisperflow record --model tiny

# Specify language (optional)
whisperflow record --lang en

# Save to file
whisperflow record --output transcription.txt

# Output as SRT subtitles
whisperflow record --format srt
```

### Transcribe Audio File

```bash
# Transcribe an audio file
whisperflow file --file recording.wav

# With options
whisperflow file --file podcast.mp3 --model tiny --lang en --output output.txt --format json
```

### Download Model Manually

```bash
# Download a specific model (tiny, base, small, medium, large)
whisperflow download --model tiny
```

### Help

```bash
whisperflow --help
whisperflow record --help
whisperflow file --help
whisperflow download --help
```

## Model Sizes

| Model  | Size   | VRAM   | Speed    | Description           |
|--------|--------|--------|----------|-----------------------|
| tiny   | 39M    | ~1 GB  | ~10x     | Smallest, fastest      |
| base   | 74M    | ~1 GB  | ~7x      | Better accuracy       |
| small  | 244M   | ~2 GB  | ~4x      | Good accuracy         |
| medium | 769M   | ~5 GB  | ~2x      | High accuracy         |
| large  | 1550M  | ~10 GB | 1x       | Best accuracy         |

Models are downloaded automatically on first use and cached in `~/.cache/whisperflow/`.

## Supported Audio Formats

- MP3
- WAV
- OGG Vorbis
- FLAC
- M4A
- AAC

## Output Formats

- **text** (default): Plain text transcription
- **json**: Structured JSON with metadata
- **srt**: SubRip subtitle format with timestamps

## Privacy

Whisperflow is designed with privacy in mind:

- No cloud API calls
- All processing happens locally on your machine
- No telemetry or data collection
- Models are cached locally in your user directory

## Development

```bash
# Run tests
cargo test

# Build release version
cargo build --release

# Run with logging
RUST_LOG=debug cargo run -- record
```

## License

MIT License - see LICENSE file for details

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

- [OpenAI Whisper](https://github.com/openai/whisper) - The original Whisper model
- [whisper.cpp](https://github.com/ggerganov/whisper.cpp) - C++ implementation
- [whisper-rs](https://github.com/tazz4843/whisper-rs) - Rust bindings
- [mutter](https://github.com/sigaloid/mutter) - Easy-to-use Rust wrapper

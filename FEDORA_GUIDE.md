# Fedora Quick Start Guide

## Step 1: Install Dependencies

Run the install script (requires sudo):

```bash
sudo ./install-fedora.sh
```

Or manually install:

```bash
sudo dnf install -y alsa-lib-devel pulseaudio-libs-devel vulkan-loader-devel vulkan-tools shaderc-devel gcc make cmake
```

## Step 2: Build whisperflow

```bash
cd /home/ritu/whisperflow
source $HOME/.cargo/env
cargo build --release
```

This will take a few minutes on first run as it downloads dependencies and compiles.

## Step 3: Test with a file transcription

```bash
# Test with an existing audio file
./target/release/whisperflow file --file /path/to/audio.wav
```

## Step 4: Use Hold-to-Speak Mode

The easiest way to use whisperflow is the hold-to-speak mode!

### Option A: Run with sudo (easiest for testing)

```bash
sudo ./target/release/whisperflow hold
```

**Usage:**
1. Press and HOLD the Super/Windows key
2. Speak while holding the key
3. RELEASE the key to transcribe
4. Text is automatically copied to clipboard!

### Option B: Add user to input group (recommended for daily use)

```bash
# Add your user to the input group
sudo usermod -aG input $USER

# Log out and log back in (or restart)

# Now run without sudo
./target/release/whisperflow hold
```

### Different Key Options

```bash
# Use F12 key instead of Super
sudo ./target/release/whisperflow hold --key f12

# Available keys: super, f9, f10, f11, f12, ctrl, alt, shift
```

## Step 5: Download a model (optional)

Models are downloaded automatically on first use, but you can pre-download:

```bash
./target/release/whisperflow download --model tiny
```

## Available Models

- **tiny** (39M) - Fastest, ~10x speed, default
- **base** (74M) - Better accuracy, ~7x speed
- **small** (244M) - Good accuracy, ~4x speed
- **medium** (769M) - High accuracy, ~2x speed
- **large** (1550M) - Best accuracy, 1x speed

## Troubleshooting

### "No default input device found"
Make sure your microphone is connected and recognized:

```bash
# List audio devices
pactl list sources

# Or use ALSA
aplay -l
arecord -l
```

### "Permission denied" when running hold mode
Either run with sudo or add your user to the input group (see Step 4).

### "Failed to find keyboard device"
Check if your keyboard is at `/dev/input/by-path/`:

```bash
ls /dev/input/by-path/
```

### Build fails with "alsa.pc not found"
Install ALSA development files:

```bash
sudo dnf install alsa-lib-devel
```

## Tips

- Use the **tiny** model for fastest transcription (default)
- Hold mode works best with short to medium speeches (1-60 seconds)
- Transcribed text is automatically copied to clipboard
- Press Ctrl+C to exit the hold-to-speak mode

## Next Steps

- Create a systemd service to run hold-to-speak in background
- Configure your desktop environment for easy access
- Try different models for better accuracy
- Explore other features like file transcription and SRT export

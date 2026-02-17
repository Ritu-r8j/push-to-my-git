# whisperflow - Operation Guide

**Last Updated:** 2026-02-17
**Version:** 0.1.0

---

## 🚨 IMPORTANT - DO THIS FIRST!

### Step 1: Log Out and Log Back In (REQUIRED!)

The audio group changes **only take effect after you log out and log back in.**

```
1. Save any open work
2. Log out of your Fedora session
3. Log back in
```

**This is critical - whisperflow will not access your microphone without this!**

---

## ✅ Pre-Flight Check

### Verify You're in Audio Group

After logging back in, run:

```bash
groups | grep audio
```

If you see "audio" in the output, you're good!

If not, run:

```bash
sudo usermod -aG audio $USER
# Then log out and log back in again
```

---

## 🧪 Step 2: Test Everything

### Run the Test Script

```bash
/home/ritu/whisperflow/test.sh
```

This tests:
- ✅ Audio group membership
- ✅ Microphone detection
- ✅ Microphone recording
- ✅ Microphone playback
- ✅ whisperflow recording

**Expected output:** All tests should pass (✅)

---

## 🎤 Step 3: Start Using whisperflow

### Mode 1: Hold-to-Speak (RECOMMENDED)

This is the easiest way to use whisperflow!

```bash
sudo whisperflow hold
```

**How it works:**
1. Press and **HOLD** the **Super/Windows** key
2. **Speak** while holding the key
3. **RELEASE** the key
4. **Text appears** and is **copied to clipboard** automatically!

**Available keys:**
```bash
# Use F12 key (good alternative)
sudo whisperflow hold --key f12

# Other options: f9, f10, f11, ctrl, alt, shift
```

---

### Mode 2: Record Normally

```bash
whisperflow record
# Press Ctrl+C to stop recording
```

### Mode 3: Transcribe Audio File

```bash
whisperflow file --file /path/to/audio.wav
```

---

### Mode 4: Download Model Manually

Models download automatically on first use, but you can pre-download:

```bash
whisperflow download --model tiny
# Available: tiny, base, small, medium, large-v1, large-v2, large-v3
```

---

## 🎯 Daily Usage Workflow

### Quick Start

```bash
# 1. Start hold-to-speak mode
sudo whisperflow hold

# 2. When you see "Waiting for you to press super..."
#    Press and HOLD Super key
#    Speak your message
#    RELEASE Super key

# 3. Your text appears and is copied to clipboard!
# 4. Paste anywhere with Ctrl+V
```

### Example Workflow

```
1. Run: sudo whisperflow hold
2. Press and HOLD Super key
3. Say: "Hello, this is a test of the voice to text system"
4. RELEASE Super key
5. Text appears: "Hello, this is a test of the voice to text system"
6. Paste in any app with Ctrl+V
```

---

## 📋 Available Commands

```bash
# Show all commands
whisperflow --help

# Hold mode help
whisperflow hold --help

# Record mode help
whisperflow record --help

# File mode help
whisperflow file --help
```

---

## 🔧 Advanced Options

### Using Different Models

```bash
# Use base model (better accuracy, slower)
sudo whisperflow hold --model base

# Use small model (good accuracy)
sudo whisperflow hold --model small

# Use tiny model (fastest, default)
sudo whisperflow hold --model tiny
```

### Specifying Language

```bash
# Specify English for better accuracy
sudo whisperflow hold --lang en
```

### Using Different Keys

```bash
# F12 key (recommended if Super key doesn't work)
sudo whisperflow hold --key f12

# F11 key
sudo whisperflow hold --key f11

# F9, F10 also available
sudo whisperflow hold --key f9
sudo whisperflow hold --key f10

# Ctrl key
sudo whisperflow hold --key ctrl

# Alt key
sudo whisperflow hold --key alt

# Shift key
sudo whisperflow hold --key shift
```

---

## 🎯 Model Sizes and Performance

| Model  | Size   | VRAM   | Speed    | Accuracy | Use Case           |
|--------|--------|--------|----------|-----------|-------------------|
| tiny   | 39M    | ~1 GB  | ~10x     | Good      | Quick notes, fastest |
| base   | 74M    | ~1 GB  | ~7x      | Better    | General use        |
| small  | 244M   | ~2 GB  | ~4x      | Good      | Better accuracy     |
| medium | 769M   | ~5 GB  | ~2x      | Great     | High accuracy     |
| large  | 1550M  | ~10 GB | 1x       | Best      | Best accuracy     |

**Default:** tiny (recommended for most use cases)

**Models are cached in:** `~/.cache/whisperflow/`

---

## 🔌 Troubleshooting

### Issue: "Failed to get default input config"

**Solution:**
```bash
# 1. Make sure you're in audio group
groups | grep audio

# 2. If not, add yourself and re-login
sudo usermod -aG audio $USER
# Log out and log back in

# 3. Run test script to verify
/home/ritu/whisperflow/test.sh
```

### Issue: "No keyboard device found"

**Solution:**
```bash
# Check if keyboard device exists
ls /dev/input/by-path/

# If empty, you may need to run with sudo
sudo whisperflow hold
```

### Issue: No audio recording

**Solution:**
```bash
# 1. Test microphone directly
arecord -D hw:1,0 -f cd -d 2 /tmp/test.wav
aplay /tmp/test.wav

# 2. If this fails, check audio hardware
arecord -l

# 3. Restart audio system
pulseaudio --kill
pulseaudio --start

# 4. Make sure microphone is not muted
pactl set-source-mute @DEFAULT_SOURCE@ 0
pactl set-source-volume @DEFAULT_SOURCE@ 100%
```

### Issue: Transcription is poor quality

**Solutions:**
```bash
# 1. Use a larger model
sudo whisperflow hold --model base

# 2. Speak more clearly and slowly
# 3. Reduce background noise
# 4. Get closer to microphone

# 5. Specify language if known
sudo whisperflow hold --lang en
```

### Issue: Clipboard not working

**Solution:**
- This can happen with some desktop environments
- Check that the text appears in the terminal first
- Manual copy: Select text with mouse and paste with middle-click

---

## 🚀 Running Without sudo (After Initial Setup)

### Add to input group for keyboard access

```bash
sudo usermod -aG input $USER
# Log out and log back in
```

### After adding to input group

You can run:

```bash
# Without sudo for audio (already in audio group)
whisperflow hold

# Still need sudo for keyboard access unless in input group
sudo whisperflow hold
```

**Recommendation:** Keep using `sudo whisperflow hold` for simplicity.

---

## 📁 File Locations

| Item | Location |
|-------|----------|
| whisperflow binary | `/usr/local/bin/whisperflow` |
| Whisper models | `~/.cache/whisperflow/` |
| Test script | `/home/ritu/whisperflow/test.sh` |
| Source code | `/home/ritu/whisperflow/` |

---

## 🎓 Tips for Best Results

1. **Speak clearly and at a moderate pace**
2. **Minimize background noise** (close windows, turn off fans)
3. **Get closer to microphone** (within 1-2 feet)
4. **Keep speeches short** (1-30 seconds works best)
5. **Use appropriate model** (tiny for speed, small/medium for accuracy)
6. **Specify language** if known for better accuracy
7. **Test first** with simple phrases

---

## 🔐 Security and Privacy

- ✅ **100% Local** - No cloud API calls
- ✅ **No data collection** - No telemetry
- ✅ **Models cached locally** - Downloaded once, reused
- ✅ **No internet required** - Works offline after initial download

---

## 📞 Getting Help

### Check Documentation

```bash
# Main help
whisperflow --help

# Command-specific help
whisperflow hold --help
whisperflow record --help
whisperflow file --help
```

### View This Guide

```bash
cat /home/ritu/whisperflow/doc/OPERATION_GUIDE.md
```

### Run Diagnostic Test

```bash
/home/ritu/whisperflow/test.sh
```

---

## 🔄 Quick Reference

### Common Commands

```bash
# Start hold-to-speak
sudo whisperflow hold

# Record audio
whisperflow record

# Transcribe file
whisperflow file --file audio.wav

# Download model
whisperflow download --model tiny

# Check audio group
groups | grep audio

# Test audio
arecord -l

# Test whisperflow
/home/ritu/whisperflow/test.sh
```

### Hold-to-Speak Keys

- `super` (default, Windows/Meta key)
- `f12` (good alternative)
- `f11`, `f10`, `f9`
- `ctrl`, `alt`, `shift`

---

## 🎉 You're All Set!

After completing these steps:

1. ✅ Log out and log back in (done?)
2. ✅ Run test script (done?)
3. ✅ Start using whisperflow (hold-to-speak mode)

**You can now speak and have your words transcribed instantly!**

---

## 📞 Support

If you encounter issues not covered in this guide:

1. Check audio: `arecord -l`
2. Check groups: `groups`
3. Run diagnostics: `/home/ritu/whisperflow/test.sh`
4. Check logs: Look for error messages in terminal

---

**Happy transcribing! 🎤**

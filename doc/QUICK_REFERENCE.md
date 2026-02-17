# whisperflow Quick Reference

## 🚨 First Thing To Do: Log Out & Log Back In!

**Audio group changes require re-login to take effect!**

---

## 🎮 Quick Start

```bash
# 1. Log out and log back in (REQUIRED!)

# 2. Test everything
/home/ritu/whisperflow/test.sh

# 3. Start hold-to-speak
sudo whisperflow hold

# 4. Press and HOLD Super key, speak, RELEASE Super key
# 5. Text appears and is copied to clipboard!
```

---

## 📋 Essential Commands

```bash
# Hold-to-speak (recommended)
sudo whisperflow hold

# Use F12 key instead
sudo whisperflow hold --key f12

# Record normally
whisperflow record

# Transcribe file
whisperflow file --file audio.wav

# Download model
whisperflow download --model tiny

# Run diagnostics
/home/ritu/whisperflow/test.sh

# Help
whisperflow --help
```

---

## 🎯 Hold-to-Speak Workflow

1. Run: `sudo whisperflow hold`
2. Press and **HOLD** Super key
3. **Speak** while holding
4. **RELEASE** Super key
5. **Text appears** and is copied to clipboard!
6. **Paste** anywhere with Ctrl+V

---

## 🔧 Available Keys

- `super` (default, Windows key)
- `f12` (recommended alternative)
- `f11`, `f10`, `f9`
- `ctrl`, `alt`, `shift`

---

## 🎤 Model Options

- `tiny` (39MB) - Fastest, default
- `base` (74MB) - Better accuracy
- `small` (244MB) - Good accuracy
- `medium` (769MB) - High accuracy
- `large-v1/v2/v3` (1.5GB+) - Best accuracy

---

## 🔌 Troubleshooting

**Audio not working?**
```bash
# Check audio group
groups | grep audio

# If not in group, add and re-login
sudo usermod -aG audio $USER
# Log out and log back in

# Test audio
arecord -l
```

**Keyboard not working?**
```bash
# Run with sudo
sudo whisperflow hold
```

**Poor transcription?**
```bash
# Use larger model
sudo whisperflow hold --model base

# Specify language
sudo whisperflow hold --lang en

# Speak clearly, reduce noise
```

---

## 📁 File Locations

- Binary: `/usr/local/bin/whisperflow`
- Models: `~/.cache/whisperflow/`
- Test script: `/home/ritu/whisperflow/test.sh`
- Guide: `/home/ritu/whisperflow/doc/OPERATION_GUIDE.md`

---

## 🎓 Tips

- Speak clearly and at moderate pace
- Keep speeches short (1-30 seconds)
- Reduce background noise
- Use appropriate model for your needs

---

**For detailed instructions:** See `OPERATION_GUIDE.md`

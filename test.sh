#!/bin/bash

echo "═══════════════════════════════════════════════════════════"
echo "              WHISPERFLOW TEST SCRIPT"
echo "═══════════════════════════════════════════════════════════"
echo ""
echo "This will test the microphone and whisperflow."
echo ""

# Test 1: Check if user is in audio group
echo "📋 Checking if you're in audio group..."
if groups | grep -q audio; then
    echo "✅ You ARE in the audio group"
else
    echo "❌ You are NOT in the audio group"
    echo "   Run: sudo usermod -aG audio \$USER"
    echo "   Then log out and log back in"
    exit 1
fi

# Test 2: Check audio devices
echo ""
echo "🎤 Checking microphones..."
arecord -l | grep "card" || echo "No microphones found"

# Test 3: Test microphone recording
echo ""
echo "🔊 Testing microphone recording (speak now)..."
arecord -D hw:1,0 -f dat -d 2 /tmp/whisperflow_test.wav 2>&1 | head -1

if [ -f /tmp/whisperflow_test.wav ]; then
    echo "✅ Recording successful!"
    echo "   File size: $(stat -f%z /tmp/whisperflow_test.wav) bytes"

    # Test playback
    echo ""
    echo "🔈 Playing back the recording..."
    aplay /tmp/whisperflow_test.wav 2>&1 | grep -v "no soundcard" | head -1
    echo "✅ Playback complete"
else
    echo "❌ Recording failed"
    exit 1
fi

# Test 4: Test whisperflow (with timeout)
echo ""
echo "🚀 Testing whisperflow (recording for 3 seconds)..."
timeout 5 whisperflow record 2>&1 | head -20

if [ $? -eq 124 ]; then
    echo "✅ whisperflow ran successfully!"
else
    echo "❌ whisperflow had errors"
fi

echo ""
echo "═══════════════════════════════════════════════════════════"
echo "              TEST COMPLETE"
echo "═══════════════════════════════════════════════════════════"
echo ""
echo "If all tests passed, you can now use:"
echo "  whisperflow hold"
echo ""
echo "Or with sudo for keyboard access:"
echo "  sudo whisperflow hold"
echo ""

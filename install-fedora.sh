#!/bin/bash

set -e

echo "🚀 Installing whisperflow dependencies on Fedora..."

# Check if running as root
if [ "$EUID" -ne 0 ]; then 
    echo "Please run as root or with sudo"
    exit 1
fi

# Install development dependencies
echo "📦 Installing system dependencies..."
dnf install -y \
    alsa-lib-devel \
    pulseaudio-libs-devel \
    vulkan-loader-devel \
    vulkan-tools \
    shaderc-devel \
    gcc \
    make \
    cmake

echo "✅ System dependencies installed successfully!"
echo ""
echo "Now run the following to build whisperflow:"
echo "  cd /home/ritu/whisperflow"
echo "  source \$HOME/.cargo/env"
echo "  cargo build --release"
echo ""
echo "To use hold-to-speak mode, either:"
echo "  1. Run with sudo: sudo ./target/release/whisperflow hold"
echo "  2. Or add your user to the 'input' group:"
echo "     sudo usermod -aG input \$USER"
echo "     Then log out and log back in"

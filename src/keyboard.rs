use anyhow::{Context, Result};
use evdev::{Device, Key, InputEventKind, AttributeSet, InputEvent, EventType};
use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tracing::info;

pub fn find_keyboard_device_path() -> Result<PathBuf> {
    let devices_dir = Path::new("/dev/input/by-path");

    if !devices_dir.exists() {
        return Err(anyhow::anyhow!("Input devices directory not found"));
    }

    let entries = fs::read_dir(devices_dir)
        .context("Failed to read input devices directory")?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if let Some(name) = path.file_name() {
            if let Some(name_str) = name.to_str() {
                if name_str.contains("kbd") || name_str.contains("event-kbd") {
                    info!("Found keyboard device: {}", path.display());
                    return Ok(path);
                }
            }
        }
    }

    Err(anyhow::anyhow!("No keyboard device found"))
}

pub fn capture_key(key: Key) -> Result<(bool, bool)> {
    let device_path = find_keyboard_device_path()?;
    let mut device = Device::open(&device_path)
        .context("Failed to create evdev device")?;
    
    let mut is_pressed = false;
    let mut was_pressed = false;
    
    for event in device.fetch_events().context("Failed to fetch events")? {
        if let InputEventKind::Key(event_key) = event.kind() {
            if event_key == key {
                match event.value() {
                    0 => {
                        is_pressed = false;
                        break;
                    }
                    1 => {
                        is_pressed = true;
                        was_pressed = true;
                    }
                    _ => {}
                }
            }
        }
    }
    
    Ok((was_pressed, is_pressed))
}

pub async fn wait_for_key_release(key: Key) -> Result<()> {
    let device_path = find_keyboard_device_path()?;
    let mut device = Device::open(&device_path)
        .context("Failed to create evdev device")?;
    
    loop {
        for event in device.fetch_events().context("Failed to fetch events")? {
            if let InputEventKind::Key(event_key) = event.kind() {
                if event_key == key && event.value() == 0 {
                    return Ok(());
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

pub fn key_name_to_key(name: &str) -> Result<Key> {
    match name.to_lowercase().as_str() {
        "super" | "sup" | "mod" | "meta" | "windows" => Ok(Key::KEY_LEFTMETA),
        "leftmeta" => Ok(Key::KEY_LEFTMETA),
        "rightmeta" => Ok(Key::KEY_RIGHTMETA),
        "f12" => Ok(Key::KEY_F12),
        "f11" => Ok(Key::KEY_F11),
        "f10" => Ok(Key::KEY_F10),
        "f9" => Ok(Key::KEY_F9),
        "f8" => Ok(Key::KEY_F8),
        "control" | "ctrl" => Ok(Key::KEY_LEFTCTRL),
        "alt" => Ok(Key::KEY_LEFTALT),
        "shift" => Ok(Key::KEY_RIGHTSHIFT),
        "leftshift" => Ok(Key::KEY_LEFTSHIFT),
        "rightshift" => Ok(Key::KEY_RIGHTSHIFT),
        _ => Err(anyhow::anyhow!("Unsupported key: {}. Supported: super, f9-f12, ctrl, alt, shift, leftshift, rightshift", name)),
    }
}

#[allow(dead_code)]
pub fn print_instructions(key_name: &str) {
    println!();
    println!("═══════════════════════════════════════════════════════════════");
    println!("              HOLD-TO-SPEAK MODE");
    println!("═══════════════════════════════════════════════════════════════");
    println!();
    println!("🎤  Press and HOLD the {} key to speak", key_name);
    println!("🎬  RELEASE the {} key to transcribe", key_name);
    println!("✨  Your text will be copied to clipboard AND typed instantly!");
    println!();
    println!("  Waiting for you to press {}...", key_name);
    println!();
    println!("  Press Ctrl+C to exit");
    println!("═══════════════════════════════════════════════════════════════");
    println!();
}

pub fn check_root_permissions() -> Result<()> {
    if nix::unistd::Uid::effective().is_root() {
        return Ok(());
    }

    // Check if user is in the 'input' group (can access /dev/input/* without root)
    if let Ok(output) = std::process::Command::new("id").arg("-Gn").output() {
        if let Ok(groups) = String::from_utf8(output.stdout) {
            if groups.split_whitespace().any(|g| g == "input") {
                return Ok(());
            }
        }
    }

    Err(anyhow::anyhow!(
        "Hold-to-speak mode requires root privileges or input group membership.\n\
         Either run with sudo, or add your user to the 'input' group:\n\
         sudo usermod -aG input $USER\n\
         Then log out and log back in."
    ))
}

// --- Virtual Keyboard for Auto-Typing ---

pub struct VirtualKeyboard {
    device: VirtualDevice,
}

impl VirtualKeyboard {
    pub fn new() -> Result<Self> {
        let mut keys = AttributeSet::<Key>::new();
        
        // Add common keys to the supported set
        let common_keys = [
            Key::KEY_SPACE, Key::KEY_ENTER, Key::KEY_BACKSPACE, Key::KEY_TAB,
            Key::KEY_LEFTSHIFT, Key::KEY_RIGHTSHIFT,
            Key::KEY_MINUS, Key::KEY_EQUAL, Key::KEY_LEFTBRACE, Key::KEY_RIGHTBRACE,
            Key::KEY_SEMICOLON, Key::KEY_APOSTROPHE, Key::KEY_GRAVE, Key::KEY_BACKSLASH,
            Key::KEY_COMMA, Key::KEY_DOT, Key::KEY_SLASH,
            Key::KEY_1, Key::KEY_2, Key::KEY_3, Key::KEY_4, Key::KEY_5,
            Key::KEY_6, Key::KEY_7, Key::KEY_8, Key::KEY_9, Key::KEY_0,
            Key::KEY_A, Key::KEY_B, Key::KEY_C, Key::KEY_D, Key::KEY_E, Key::KEY_F,
            Key::KEY_G, Key::KEY_H, Key::KEY_I, Key::KEY_J, Key::KEY_K, Key::KEY_L,
            Key::KEY_M, Key::KEY_N, Key::KEY_O, Key::KEY_P, Key::KEY_Q, Key::KEY_R,
            Key::KEY_S, Key::KEY_T, Key::KEY_U, Key::KEY_V, Key::KEY_W, Key::KEY_X,
            Key::KEY_Y, Key::KEY_Z,
        ];
        
        for k in common_keys {
            keys.insert(k);
        }

        let device = VirtualDeviceBuilder::new()?
            .name("Whisperflow Virtual Keyboard")
            .with_keys(&keys)?
            .build()
            .context("Failed to create virtual keyboard device")?;

        Ok(Self { device })
    }

    pub fn type_text(&mut self, text: &str) -> Result<()> {
        // Wait a tiny bit to ensure no race with key release (optional)
        std::thread::sleep(Duration::from_millis(50));

        // Trim trailing whitespace/newlines so we don't accidentally submit forms
        let clean_text = text.trim();

        for c in clean_text.chars() {
            if c == '\n' {
                // Skip newlines to prevent accidental submission
                continue;
            }
            if let Some((key, shift)) = char_to_key(c) {
                self.tap_key(key, shift)?;
            } else {
                // Handle spaces. Ignore newlines entirely to be safe.
                if c == ' ' {
                    self.tap_key(Key::KEY_SPACE, false)?;
                }
            }
        }
        Ok(())
    }

    fn tap_key(&mut self, key: Key, shift: bool) -> Result<()> {
        if shift {
            self.send_key(Key::KEY_LEFTSHIFT, 1)?;
        }
        
        self.send_key(key, 1)?; // Press
        self.send_key(key, 0)?; // Release
        
        if shift {
            self.send_key(Key::KEY_LEFTSHIFT, 0)?;
        }
        
        // Sync event
        self.device.emit(&[InputEvent::new(EventType::SYNCHRONIZATION, 0, 0)])?;
        std::thread::sleep(Duration::from_millis(5)); // small delay for stability
        Ok(())
    }

    fn send_key(&mut self, key: Key, value: i32) -> Result<()> {
        let event = InputEvent::new(EventType::KEY, key.code(), value);
        self.device.emit(&[event])?;
        Ok(())
    }
}

fn char_to_key(c: char) -> Option<(Key, bool)> {
    match c {
        'a' => Some((Key::KEY_A, false)), 'A' => Some((Key::KEY_A, true)),
        'b' => Some((Key::KEY_B, false)), 'B' => Some((Key::KEY_B, true)),
        'c' => Some((Key::KEY_C, false)), 'C' => Some((Key::KEY_C, true)),
        'd' => Some((Key::KEY_D, false)), 'D' => Some((Key::KEY_D, true)),
        'e' => Some((Key::KEY_E, false)), 'E' => Some((Key::KEY_E, true)),
        'f' => Some((Key::KEY_F, false)), 'F' => Some((Key::KEY_F, true)),
        'g' => Some((Key::KEY_G, false)), 'G' => Some((Key::KEY_G, true)),
        'h' => Some((Key::KEY_H, false)), 'H' => Some((Key::KEY_H, true)),
        'i' => Some((Key::KEY_I, false)), 'I' => Some((Key::KEY_I, true)),
        'j' => Some((Key::KEY_J, false)), 'J' => Some((Key::KEY_J, true)),
        'k' => Some((Key::KEY_K, false)), 'K' => Some((Key::KEY_K, true)),
        'l' => Some((Key::KEY_L, false)), 'L' => Some((Key::KEY_L, true)),
        'm' => Some((Key::KEY_M, false)), 'M' => Some((Key::KEY_M, true)),
        'n' => Some((Key::KEY_N, false)), 'N' => Some((Key::KEY_N, true)),
        'o' => Some((Key::KEY_O, false)), 'O' => Some((Key::KEY_O, true)),
        'p' => Some((Key::KEY_P, false)), 'P' => Some((Key::KEY_P, true)),
        'q' => Some((Key::KEY_Q, false)), 'Q' => Some((Key::KEY_Q, true)),
        'r' => Some((Key::KEY_R, false)), 'R' => Some((Key::KEY_R, true)),
        's' => Some((Key::KEY_S, false)), 'S' => Some((Key::KEY_S, true)),
        't' => Some((Key::KEY_T, false)), 'T' => Some((Key::KEY_T, true)),
        'u' => Some((Key::KEY_U, false)), 'U' => Some((Key::KEY_U, true)),
        'v' => Some((Key::KEY_V, false)), 'V' => Some((Key::KEY_V, true)),
        'w' => Some((Key::KEY_W, false)), 'W' => Some((Key::KEY_W, true)),
        'x' => Some((Key::KEY_X, false)), 'X' => Some((Key::KEY_X, true)),
        'y' => Some((Key::KEY_Y, false)), 'Y' => Some((Key::KEY_Y, true)),
        'z' => Some((Key::KEY_Z, false)), 'Z' => Some((Key::KEY_Z, true)),
        
        '1' => Some((Key::KEY_1, false)), '!' => Some((Key::KEY_1, true)),
        '2' => Some((Key::KEY_2, false)), '@' => Some((Key::KEY_2, true)),
        '3' => Some((Key::KEY_3, false)), '#' => Some((Key::KEY_3, true)),
        '4' => Some((Key::KEY_4, false)), '$' => Some((Key::KEY_4, true)),
        '5' => Some((Key::KEY_5, false)), '%' => Some((Key::KEY_5, true)),
        '6' => Some((Key::KEY_6, false)), '^' => Some((Key::KEY_6, true)),
        '7' => Some((Key::KEY_7, false)), '&' => Some((Key::KEY_7, true)),
        '8' => Some((Key::KEY_8, false)), '*' => Some((Key::KEY_8, true)),
        '9' => Some((Key::KEY_9, false)), '(' => Some((Key::KEY_9, true)),
        '0' => Some((Key::KEY_0, false)), ')' => Some((Key::KEY_0, true)),
        
        ' ' => Some((Key::KEY_SPACE, false)),
        '\n' => Some((Key::KEY_ENTER, false)),
        '\t' => Some((Key::KEY_TAB, false)),
        '-' => Some((Key::KEY_MINUS, false)), '_' => Some((Key::KEY_MINUS, true)),
        '=' => Some((Key::KEY_EQUAL, false)), '+' => Some((Key::KEY_EQUAL, true)),
        '[' => Some((Key::KEY_LEFTBRACE, false)), '{' => Some((Key::KEY_LEFTBRACE, true)),
        ']' => Some((Key::KEY_RIGHTBRACE, false)), '}' => Some((Key::KEY_RIGHTBRACE, true)),
        ';' => Some((Key::KEY_SEMICOLON, false)), ':' => Some((Key::KEY_SEMICOLON, true)),
        '\'' => Some((Key::KEY_APOSTROPHE, false)), '"' => Some((Key::KEY_APOSTROPHE, true)),
        '`' => Some((Key::KEY_GRAVE, false)), '~' => Some((Key::KEY_GRAVE, true)),
        '\\' => Some((Key::KEY_BACKSLASH, false)), '|' => Some((Key::KEY_BACKSLASH, true)),
        ',' => Some((Key::KEY_COMMA, false)), '<' => Some((Key::KEY_COMMA, true)),
        '.' => Some((Key::KEY_DOT, false)), '>' => Some((Key::KEY_DOT, true)),
        '/' => Some((Key::KEY_SLASH, false)), '?' => Some((Key::KEY_SLASH, true)),
        
        _ => None,
    }
}

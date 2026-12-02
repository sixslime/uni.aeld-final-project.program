use std::{
    collections::BTreeSet,
    convert::Infallible,
    fs::{File, OpenOptions},
    io::{self, Write},
    thread,
    time::Duration,
};
use evdev::{Device, EventSummary, KeyCode, SynchronizationCode};

const ERR_ROLLOVER: u8 = 0x01;
const KEY_REPORT_LENGTH: usize = 8;

type HidgKeyReport = [u8; 8];

#[derive(Debug)]
pub struct Hidg {
    file: File,
    host_ok: bool,
}

impl Hidg {
    pub fn open(path: &str) -> io::Result<Self> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .map(|file| Self {
                file: file,
                host_ok: true,
            })
    }
    pub fn wait_for(
        path: &str,
        poll_interval: Duration,
        max_polls: usize,
    ) -> io::Result<Option<Self>> {
        for _ in 0..max_polls {
            match Self::open(path) {
                Ok(opened) => return Ok(Some(opened)),
                Err(e) => match e.kind() {
                    io::ErrorKind::NotFound => thread::sleep(poll_interval),
                    _ => return Err(e),
                },
            }
        }
        Ok(None)
    }
    pub fn send_keys(&mut self, keys: &BTreeSet<KeyCode>) {
        let report = build_key_report(keys);
        match self.file.write(&report) {
            Ok(8) => {
                if !self.host_ok {
                    eprintln!("hidg: host reconnected.");
                    self.host_ok = true;
                }
            }
            Ok(n) => {
                eprintln!("hidg: short write of {n} bytes? this shouldn't happen!");
            }
            Err(e) => {
                if self.host_ok {
                    eprintln!("hidg: host (likely) disconnected; error: {e}");
                    self.host_ok = false;
                }
            }
        }
    }
    pub fn forward_device(&mut self, device: &mut Device) -> io::Result<Infallible> {
        device.grab()?;
        let mut pressed_buffer: BTreeSet<KeyCode> = device.get_key_state()?.iter().collect();
        self.send_keys(&pressed_buffer);
        let mut dirty = false;
        loop {
            for event in device.fetch_events()? {
                match event.destructure() {
                    EventSummary::Key(_, key, 1) => dirty |= pressed_buffer.insert(key),
                    EventSummary::Key(_, key, 0) => dirty |= pressed_buffer.remove(&key),
                    EventSummary::Synchronization(_, SynchronizationCode::SYN_REPORT, _)
                        if dirty =>
                    {
                        self.send_keys(&pressed_buffer);
                        dirty = false;
                    }
                    _ => {}
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum HidgKeyReportComponent {
    ModifierBit(u8),
    Key(u8),
}

// max 6 (virtual) key rollover, cry about it.
pub fn build_key_report(keys: &BTreeSet<KeyCode>) -> HidgKeyReport {
    // ~ format: [<modifier flags>, 0x0, <key byte> x6]
    let mut report: HidgKeyReport = [0; KEY_REPORT_LENGTH];
    let mut key_idx: usize = 2;
    for keycode in keys.iter() {
        // ~ skips unrecognized keycodes
        if let Some(component) = keycode_to_report_component(*keycode) {
            match component {
                HidgKeyReportComponent::ModifierBit(bit) => report[0] |= bit,
                HidgKeyReportComponent::Key(key_byte) => {
                    match key_idx {
                        // set all key bytes to ERR_ROLLOVER if rollover reached:
                        KEY_REPORT_LENGTH => report[2..].fill(ERR_ROLLOVER),
                        KEY_REPORT_LENGTH.. => {}
                        _ => report[key_idx] = key_byte,
                    }
                    key_idx += 1;
                }
            }
        }
    }
    report
}

pub fn keycode_to_report_component(keycode: KeyCode) -> Option<HidgKeyReportComponent> {
    use KeyCode as K;
    'modifier: {
        Some(HidgKeyReportComponent::ModifierBit(match keycode {
            K::KEY_LEFTCTRL => 0x01,
            K::KEY_LEFTSHIFT => 0x02,
            K::KEY_LEFTALT => 0x04,
            K::KEY_LEFTMETA => 0x08,
            K::KEY_RIGHTCTRL => 0x10,
            K::KEY_RIGHTSHIFT => 0x20,
            K::KEY_RIGHTALT => 0x40,
            K::KEY_RIGHTMETA => 0x80,
            _ => break 'modifier None,
        }))
    }
    .or_else(|| 'key: {
        Some(HidgKeyReportComponent::Key(match keycode {
            // letters:
            K::KEY_A => 0x04,
            K::KEY_B => 0x05,
            K::KEY_C => 0x06,
            K::KEY_D => 0x07,
            K::KEY_E => 0x08,
            K::KEY_F => 0x09,
            K::KEY_G => 0x0A,
            K::KEY_H => 0x0B,
            K::KEY_I => 0x0C,
            K::KEY_J => 0x0D,
            K::KEY_K => 0x0E,
            K::KEY_L => 0x0F,
            K::KEY_M => 0x10,
            K::KEY_N => 0x11,
            K::KEY_O => 0x12,
            K::KEY_P => 0x13,
            K::KEY_Q => 0x14,
            K::KEY_R => 0x15,
            K::KEY_S => 0x16,
            K::KEY_T => 0x17,
            K::KEY_U => 0x18,
            K::KEY_V => 0x19,
            K::KEY_W => 0x1A,
            K::KEY_X => 0x1B,
            K::KEY_Y => 0x1C,
            K::KEY_Z => 0x1D,
            // numrow:
            K::KEY_1 => 0x1E,
            K::KEY_2 => 0x1F,
            K::KEY_3 => 0x20,
            K::KEY_4 => 0x21,
            K::KEY_5 => 0x22,
            K::KEY_6 => 0x23,
            K::KEY_7 => 0x24,
            K::KEY_8 => 0x25,
            K::KEY_9 => 0x26,
            K::KEY_0 => 0x27,
            // symbols:
            K::KEY_ENTER => 0x28,
            K::KEY_ESC => 0x29,
            K::KEY_BACKSPACE => 0x2A,
            K::KEY_TAB => 0x2B,
            K::KEY_SPACE => 0x2C,
            K::KEY_MINUS => 0x2D,
            K::KEY_EQUAL => 0x2E,
            K::KEY_LEFTBRACE => 0x2F,
            K::KEY_RIGHTBRACE => 0x30,
            K::KEY_BACKSLASH => 0x31,
            K::KEY_SEMICOLON => 0x33,
            K::KEY_APOSTROPHE => 0x34,
            K::KEY_GRAVE => 0x35,
            K::KEY_COMMA => 0x36,
            K::KEY_DOT => 0x37,
            K::KEY_SLASH => 0x38,
            K::KEY_CAPSLOCK => 0x39,
            // f keys:
            K::KEY_F1 => 0x3A,
            K::KEY_F2 => 0x3B,
            K::KEY_F3 => 0x3C,
            K::KEY_F4 => 0x3D,
            K::KEY_F5 => 0x3E,
            K::KEY_F6 => 0x3F,
            K::KEY_F7 => 0x40,
            K::KEY_F8 => 0x41,
            K::KEY_F9 => 0x42,
            K::KEY_F10 => 0x43,
            K::KEY_F11 => 0x44,
            K::KEY_F12 => 0x45,
            // nav keys:
            K::KEY_SYSRQ => 0x46, // printscreen
            K::KEY_SCROLLLOCK => 0x47,
            K::KEY_PAUSE => 0x48,
            K::KEY_INSERT => 0x49,
            K::KEY_HOME => 0x4A,
            K::KEY_PAGEUP => 0x4B,
            K::KEY_DELETE => 0x4C,
            K::KEY_END => 0x4D,
            K::KEY_PAGEDOWN => 0x4E,
            K::KEY_RIGHT => 0x4F,
            K::KEY_LEFT => 0x50,
            K::KEY_DOWN => 0x51,
            K::KEY_UP => 0x52,
            // keypad:
            K::KEY_NUMLOCK => 0x53,
            K::KEY_KPSLASH => 0x54,
            K::KEY_KPASTERISK => 0x55,
            K::KEY_KPMINUS => 0x56,
            K::KEY_KPPLUS => 0x57,
            K::KEY_KPENTER => 0x58,
            K::KEY_KP1 => 0x59,
            K::KEY_KP2 => 0x5A,
            K::KEY_KP3 => 0x5B,
            K::KEY_KP4 => 0x5C,
            K::KEY_KP5 => 0x5D,
            K::KEY_KP6 => 0x5E,
            K::KEY_KP7 => 0x5F,
            K::KEY_KP8 => 0x60,
            K::KEY_KP9 => 0x61,
            K::KEY_KP0 => 0x62,
            K::KEY_KPDOT => 0x63,
            // ISO extra key next to left shift, and menu key:
            K::KEY_102ND => 0x64,
            K::KEY_COMPOSE => 0x65,
            _ => break 'key None,
        }))
    })
}

//! MCHOSE K99 V2 keyboard configuration.
//!
//! The wired keyboard exposes a vendor HID collection (usage page 0xFF00) with
//! a 519-byte feature report, report ID 0x06. Read commands echo their 7-byte
//! header; configuration data starts at response byte 8. Blocks must be read
//! before they are written: a write is a full-block overwrite, and sending a
//! short block would zero the fields this tool does not model.
//!
//! Protocol recovered from the official M HUB web bundle and verified on a
//! K99 V2 (258a:010c). See docs/KEYBOARD.md.

use crate::hidraw::HidRaw;
use std::io;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant};

pub const NAME: &str = "K99 V2";
pub const REPORT_ID: u8 = 0x06;
pub const PAYLOAD_LEN: usize = 519;
pub const KEY_COUNT: usize = 113;
pub const DIY_LEN: usize = 126;
pub const LAYER_NAMES: [&str; 3] = ["Default", "Fn", "Fn2"];
pub const RATES: [u32; 3] = [250, 500, 1000];
pub const SLEEP_OPTIONS: [u8; 8] = [0, 1, 2, 3, 5, 10, 15, 30];
pub const CUSTOM_LIGHT_MODE: u8 = 21;
pub const MAC_SWITCH_ON: u8 = 1;

pub const LIGHT_MODES: &[(u8, &str, bool, bool, bool)] = &[
    // id, label, brightness disabled, speed disabled, color disabled
    (0, "关闭", true, true, true),
    (1, "常亮模式", false, true, false),
    (2, "呼吸模式", false, false, false),
    (3, "梦幻彩虹", false, false, true),
    (4, "一触即发", false, false, false),
    (5, "雨中漫步", false, false, false),
    (7, "涟漪扩散", false, false, false),
    (8, "繁星点点", false, false, false),
    (10, "川流不息", false, false, false),
    (11, "随波逐流", false, false, false),
    (12, "如影随形", false, false, false),
    (13, "正弦光波", false, false, false),
    (15, "旋转风车", true, true, true),
    (16, "七彩瀑布", false, false, true),
    (17, "花开富贵", true, true, true),
    (CUSTOM_LIGHT_MODE, "自定义（逐键调色）", true, true, false),
];

const MIN_GAP: Duration = Duration::from_millis(30);
const WRITE_GAP: Duration = Duration::from_millis(1200);
const READ_RETRIES: usize = 6;

fn pace() {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(t) = *last {
        let since = t.elapsed();
        if since < MIN_GAP {
            sleep(MIN_GAP - since);
        }
    }
    *last = Some(Instant::now());
}

fn wait_write_slot() {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(t) = *last {
        let since = t.elapsed();
        if since < WRITE_GAP {
            sleep(WRITE_GAP - since);
        }
    }
    *last = Some(Instant::now());
}

/// Send one 519-byte payload. The report ID is not part of `payload`.
fn send(h: &HidRaw, payload: &[u8]) -> io::Result<()> {
    assert!(payload.len() <= PAYLOAD_LEN, "keyboard payload too long");
    let mut buf = vec![0u8; PAYLOAD_LEN + 1];
    buf[0] = REPORT_ID;
    buf[1..1 + payload.len()].copy_from_slice(payload);
    pace();
    h.set_feature(&buf)
}

/// One request/response transaction. Returns the feature report buffer and
/// the number of bytes the kernel reported (it may be shorter than 520 for a
/// read that returns little data).
fn transact(h: &HidRaw, payload: &[u8]) -> io::Result<(Vec<u8>, usize)> {
    send(h, payload)?;
    sleep(Duration::from_millis(90));
    let mut buf = vec![0u8; PAYLOAD_LEN + 1];
    buf[0] = REPORT_ID;
    pace();
    let n = h.get_feature(&mut buf)?;
    Ok((buf, n))
}

/// Read a block. `header` is the 7-byte read command; the reply must echo it.
fn read_block(h: &HidRaw, header: &[u8; 7], data_len: usize) -> io::Result<Vec<u8>> {
    let mut last = Vec::new();
    for attempt in 0..READ_RETRIES {
        let mut request = vec![0u8; PAYLOAD_LEN];
        request[..7].copy_from_slice(header);
        let (reply, n) = transact(h, &request)?;
        if n < 8 + data_len {
            sleep(Duration::from_millis(120 + attempt as u64 * 80));
            continue;
        }
        last = reply[..n].to_vec();
        let echo = reply[1..8] == request[..7];
        let data = &reply[8..8 + data_len];
        // A busy firmware sometimes returns the previous buffer unchanged.
        let stale = data.len() >= 4 && data[..4] == request[..4];
        if echo && !stale {
            return Ok(data.to_vec());
        }
        sleep(Duration::from_millis(120 + attempt as u64 * 80));
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "keyboard did not return block 0x{:02x} (last: {})",
            header[0],
            crate::util::hex(&last[..last.len().min(24)])
        ),
    ))
}

/// Read twice until two consecutive replies agree. Writes are full-block
/// overwrites, so a stale reply must never become the base of a write.
fn read_stable(h: &HidRaw, header: &[u8; 7], data_len: usize) -> io::Result<Vec<u8>> {
    let mut prev = read_block(h, header, data_len)?;
    for _ in 0..3 {
        sleep(Duration::from_millis(60));
        let next = read_block(h, header, data_len)?;
        if prev == next {
            return Ok(next);
        }
        prev = next;
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "keyboard keeps returning different data; retry when it is idle",
    ))
}

fn write_block(h: &HidRaw, payload: &[u8]) -> io::Result<()> {
    wait_write_slot();
    send(h, payload)?;
    sleep(Duration::from_millis(350));
    Ok(())
}

/// Send raw bytes (max 519). Read commands (first byte >= 0x80) return the
/// whole feature report; write commands return an empty vector.
pub fn raw(h: &HidRaw, payload: &[u8]) -> io::Result<Vec<u8>> {
    if payload.is_empty() || payload.len() > PAYLOAD_LEN {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "keyboard raw payload must be 1..=519 bytes",
        ));
    }
    if payload[0] < 0x80 {
        write_block(h, payload)?;
        return Ok(Vec::new());
    }
    let (reply, n) = transact(h, payload)?;
    Ok(reply[..n].to_vec())
}

// ------------------------------------------------------------------ identity

/// Wired K99 V2: SinoWealth/BY Tech controller, product name "K99 V2".
pub fn is_k99_v2(name: &str) -> bool {
    let upper = name.to_ascii_uppercase().replace('_', " ");
    upper.contains("K99 V2") || upper.contains("K99V2")
}

pub fn is_keyboard_node(node: &crate::hidraw::Node) -> bool {
    node.vid == 0x258a
        && node.pid == 0x010c
        && is_k99_v2(&node.name)
        && crate::hidraw::has_keyboard_collection(&node.descriptor)
}

/// Battery level and the status byte (high nibble full, low nibble charge).
pub fn read_battery(h: &HidRaw) -> io::Result<(u8, u8)> {
    let data = read_stable(h, &[0x87, 0x00, 0x00, 0x01, 0x00, 0x02, 0x00], 2)?;
    Ok((data[0], data[1]))
}

// --------------------------------------------------------------- performance

pub const PERF_LEN: usize = 128;

#[derive(Clone, PartialEq)]
pub struct Performance {
    data: Vec<u8>,
}

impl Performance {
    pub fn read(h: &HidRaw) -> io::Result<Self> {
        let data = read_stable(h, &[0x84, 0x00, 0x00, 0x01, 0x00, 0x80, 0x00], PERF_LEN)?;
        Ok(Self { data })
    }

    pub fn from_raw(data: Vec<u8>) -> io::Result<Self> {
        if data.len() != PERF_LEN {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "performance block is {} bytes, expected {PERF_LEN}",
                    data.len()
                ),
            ));
        }
        Ok(Self { data })
    }

    pub fn raw(&self) -> &[u8] {
        &self.data
    }

    pub fn rate_hz(&self) -> u32 {
        match self.data[1] {
            1 => 250,
            2 => 500,
            3 => 1000,
            _ => 0,
        }
    }

    pub fn set_rate_hz(&mut self, hz: u32) -> Result<(), String> {
        let index = RATES
            .iter()
            .position(|r| *r == hz)
            .ok_or_else(|| format!("该键盘支持 250/500/1000 Hz，不支持 {hz} Hz"))?;
        self.data[1] = index as u8 + 1;
        Ok(())
    }

    pub fn sleep_minutes(&self) -> u8 {
        self.data[24] / 2
    }

    pub fn set_sleep_minutes(&mut self, minutes: u8) -> Result<(), String> {
        if minutes > 127 {
            return Err("休眠范围是 0-127 分钟".into());
        }
        self.data[24] = minutes * 2;
        Ok(())
    }

    pub fn latency_speed(&self) -> bool {
        self.data[3] == 0
    }

    pub fn set_latency_speed(&mut self, speed: bool) {
        self.data[3] = if speed { 0 } else { 2 };
    }

    pub fn win_key_locked(&self) -> bool {
        self.data[15] != 0
    }

    pub fn set_win_key_locked(&mut self, locked: bool) {
        self.data[15] = u8::from(locked);
    }

    pub fn mac_mode(&self) -> bool {
        self.data[27] == MAC_SWITCH_ON
    }

    pub fn set_mac_mode(&mut self, on: bool) {
        self.data[27] = if on { MAC_SWITCH_ON } else { 0 };
    }

    pub fn light_type(&self) -> u8 {
        self.data[9]
    }

    pub fn set_light_type(&mut self, value: u8) {
        self.data[9] = value;
    }

    pub fn light_mode(&self) -> u8 {
        self.data[10]
    }

    pub fn set_light_mode(&mut self, mode: u8) {
        self.data[10] = mode;
    }

    /// Byte offset of the brightness byte for a light effect, if it has one.
    pub fn light_slot(mode: u8) -> Option<usize> {
        match mode {
            1..=5 => Some(58 + (mode as usize - 1) * 2),
            7 | 8 => Some(70 + (mode as usize - 7) * 2),
            10..=13 => Some(76 + (mode as usize - 10) * 2),
            15 => Some(84),
            16 | 17 => Some(88 + (mode as usize - 16) * 2),
            _ => None,
        }
    }

    pub fn brightness(&self, mode: u8) -> u8 {
        Self::light_slot(mode).map(|i| self.data[i]).unwrap_or(0)
    }

    pub fn set_brightness(&mut self, mode: u8, value: u8) -> Result<(), String> {
        let i = Self::light_slot(mode).ok_or_else(|| format!("灯效 {mode} 没有亮度设置"))?;
        self.data[i] = value.min(100);
        Ok(())
    }

    fn packed(&self, mode: u8) -> Option<u8> {
        Self::light_slot(mode).map(|i| self.data[i + 1])
    }

    /// The bundle's read and write layouts disagree about the nibble order.
    /// Speed is 0-4 and multi-color is normally 0 or 7, so pick by range.
    pub fn speed(&self, mode: u8) -> u8 {
        self.packed(mode)
            .map(|b| {
                let (hi, lo) = (b >> 4, b & 0x0F);
                if hi <= 4 { hi } else { lo }
            })
            .unwrap_or(0)
    }

    pub fn multi_color(&self, mode: u8) -> u8 {
        self.packed(mode)
            .map(|b| {
                let (hi, lo) = (b >> 4, b & 0x0F);
                if hi > 4 {
                    hi
                } else if lo > 4 {
                    lo
                } else {
                    lo
                }
            })
            .unwrap_or(0)
    }

    pub fn set_speed(&mut self, mode: u8, value: u8) -> Result<(), String> {
        if value > 4 {
            return Err("灯效速度是 0-4".into());
        }
        let i = Self::light_slot(mode).ok_or_else(|| format!("灯效 {mode} 没有速度设置"))?;
        let multi = self.multi_color(mode) & 0x0F;
        self.data[i + 1] = (value << 4) | multi;
        Ok(())
    }

    pub fn set_multi_color(&mut self, mode: u8, value: u8) -> Result<(), String> {
        let i = Self::light_slot(mode).ok_or_else(|| format!("灯效 {mode} 没有多彩设置"))?;
        let speed = self.speed(mode) & 0x0F;
        self.data[i + 1] = (speed << 4) | (value & 0x0F);
        Ok(())
    }

    pub fn write(&mut self, h: &HidRaw) -> io::Result<()> {
        let mut payload = vec![0x04, 0x00, 0x00, 0x01, 0x00, 0x80, 0x00];
        payload.extend_from_slice(&self.data);
        for attempt in 0..2 {
            write_block(h, &payload)?;
            let got = Self::read(h)?;
            if got.data == self.data {
                return Ok(());
            }
            if attempt == 0 {
                sleep(Duration::from_millis(250));
            }
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "keyboard did not save the performance settings (read-back mismatch)",
        ))
    }
}

// ------------------------------------------------------------------ lighting

pub const LIGHT_LEN: usize = 490;

#[derive(Clone, PartialEq)]
pub struct Light {
    data: Vec<u8>,
}

impl Light {
    pub fn read(h: &HidRaw) -> io::Result<Self> {
        let data = read_stable(h, &[0x8a, 0x00, 0x00, 0x01, 0x00, 0x00, 0x02], LIGHT_LEN)?;
        Ok(Self { data })
    }

    pub fn from_raw(data: Vec<u8>) -> io::Result<Self> {
        if data.len() != LIGHT_LEN {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("light block is {} bytes, expected {LIGHT_LEN}", data.len()),
            ));
        }
        Ok(Self { data })
    }

    pub fn raw(&self) -> &[u8] {
        &self.data
    }

    pub fn color_offset(mode: u8) -> Option<usize> {
        match mode {
            1 => Some(21),
            2 => Some(42),
            3 => Some(63),
            4 => Some(84),
            5 => Some(105),
            7 => Some(147),
            8 => Some(168),
            10 => Some(210),
            11 => Some(231),
            12 => Some(252),
            13 => Some(273),
            _ => None,
        }
    }

    pub fn color(&self, mode: u8) -> Option<[u8; 3]> {
        let i = Self::color_offset(mode)?;
        Some([self.data[i], self.data[i + 1], self.data[i + 2]])
    }

    pub fn set_color(&mut self, mode: u8, rgb: [u8; 3]) -> Result<(), String> {
        let i = Self::color_offset(mode).ok_or_else(|| format!("灯效 {mode} 没有单色设置"))?;
        self.data[i..i + 3].copy_from_slice(&rgb);
        Ok(())
    }

    pub fn write(&mut self, h: &HidRaw) -> io::Result<()> {
        let mut payload = vec![0x0a, 0x00, 0x00, 0x01, 0x00, 0x00, 0x02];
        payload.extend_from_slice(&self.data);
        payload.extend_from_slice(&[0u8; 16]);
        payload.extend_from_slice(&[0x5a, 0xa5, 0x00, 0x00, 0x00, 0x00]);
        debug_assert_eq!(payload.len(), PAYLOAD_LEN);
        for attempt in 0..2 {
            write_block(h, &payload)?;
            let got = Self::read(h)?;
            if got.data == self.data {
                return Ok(());
            }
            if attempt == 0 {
                sleep(Duration::from_millis(250));
            }
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "keyboard did not save the light colors (read-back mismatch)",
        ))
    }
}

// ------------------------------------------------------------------ key maps

pub const KEY_DATA_LEN: usize = KEY_COUNT * 4;

#[derive(Clone, PartialEq)]
pub struct KeyLayer {
    data: Vec<u8>,
    layer: u8,
}

impl KeyLayer {
    pub fn read(h: &HidRaw, layer: u8) -> io::Result<Self> {
        if layer > 2 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "layer must be 0-2",
            ));
        }
        let data = read_stable(
            h,
            &[0x83, layer, 0x00, 0x01, 0x00, 0xf8, 0x01],
            KEY_DATA_LEN,
        )?;
        Ok(Self { data, layer })
    }

    pub fn from_raw(layer: u8, data: Vec<u8>) -> io::Result<Self> {
        if layer > 2 || data.len() != KEY_DATA_LEN {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("key layer must be 0-2 and {KEY_DATA_LEN} bytes"),
            ));
        }
        Ok(Self { data, layer })
    }

    pub fn raw(&self) -> &[u8] {
        &self.data
    }

    pub fn get(&self, index: usize) -> Option<[u8; 4]> {
        let i = index * 4;
        (index < KEY_COUNT).then(|| {
            [
                self.data[i],
                self.data[i + 1],
                self.data[i + 2],
                self.data[i + 3],
            ]
        })
    }

    pub fn set(&mut self, index: usize, code: [u8; 4]) -> Result<(), String> {
        if index >= KEY_COUNT {
            return Err(format!("按键序号需要在 0-{} 之间", KEY_COUNT - 1));
        }
        let i = index * 4;
        self.data[i..i + 4].copy_from_slice(&code);
        Ok(())
    }

    pub fn write(&mut self, h: &HidRaw) -> io::Result<()> {
        let mut payload = vec![0x03, self.layer, 0x00, 0x01, 0x00, 0xf8, 0x01];
        payload.extend_from_slice(&self.data);
        payload.extend_from_slice(&[0u8; 58]);
        payload.extend_from_slice(&[0x5a, 0xa5]);
        debug_assert_eq!(payload.len(), PAYLOAD_LEN);
        for attempt in 0..2 {
            write_block(h, &payload)?;
            let got = Self::read(h, self.layer)?;
            if got.data == self.data {
                return Ok(());
            }
            if attempt == 0 {
                sleep(Duration::from_millis(250));
            }
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "keyboard did not save the key layer (read-back mismatch)",
        ))
    }
}

// --------------------------------------------------------------- per-key RGB

pub const DIY_DATA_LEN: usize = DIY_LEN * 3;

#[derive(Clone, PartialEq)]
pub struct Diy {
    data: Vec<u8>,
}

impl Diy {
    pub fn read(h: &HidRaw) -> io::Result<Self> {
        let data = read_stable(h, &[0x86, 0x00, 0x00, 0x01, 0x00, 0x7a, 0x01], DIY_DATA_LEN)?;
        Ok(Self { data })
    }

    pub fn from_raw(data: Vec<u8>) -> io::Result<Self> {
        if data.len() != DIY_DATA_LEN {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("DIY block is {} bytes, expected {DIY_DATA_LEN}", data.len()),
            ));
        }
        Ok(Self { data })
    }

    pub fn raw(&self) -> &[u8] {
        &self.data
    }

    pub fn set(&mut self, index: usize, rgb: [u8; 3]) -> Result<(), String> {
        if index >= DIY_LEN {
            return Err(format!("灯珠序号需要在 0-{} 之间", DIY_LEN - 1));
        }
        self.data[index] = rgb[0];
        self.data[DIY_LEN + index] = rgb[1];
        self.data[DIY_LEN * 2 + index] = rgb[2];
        Ok(())
    }

    pub fn fill(&mut self, rgb: [u8; 3]) {
        self.data.fill(0);
        for i in 0..DIY_LEN {
            let _ = self.set(i, rgb);
        }
    }

    pub fn write(&mut self, h: &HidRaw) -> io::Result<()> {
        let mut payload = vec![0x06, 0x00, 0x00, 0x01, 0x00, 0x80, 0x01];
        payload.extend_from_slice(&self.data);
        for attempt in 0..2 {
            write_block(h, &payload)?;
            let got = Self::read(h)?;
            if got.data == self.data {
                return Ok(());
            }
            if attempt == 0 {
                sleep(Duration::from_millis(250));
            }
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "keyboard did not save the per-key colors (read-back mismatch)",
        ))
    }
}

// ------------------------------------------------------------------ names

pub fn light_mode(name: &str) -> Option<u8> {
    if let Ok(id) = name.parse::<u8>() {
        return LIGHT_MODES.iter().any(|(i, ..)| *i == id).then_some(id);
    }
    LIGHT_MODES
        .iter()
        .find(|(_, label, ..)| *label == name)
        .map(|(id, ..)| *id)
}

pub fn light_name(mode: u8) -> &'static str {
    LIGHT_MODES
        .iter()
        .find(|(id, ..)| *id == mode)
        .map(|(_, label, ..)| *label)
        .unwrap_or("未知灯效")
}

pub fn layer_code(name: &str) -> Option<u8> {
    match name.to_ascii_lowercase().as_str() {
        "0" | "default" | "def" => Some(0),
        "1" | "fn" => Some(1),
        "2" | "fn2" => Some(2),
        _ => None,
    }
}

pub fn key_index(name: &str) -> Option<usize> {
    KEY_NAMES
        .iter()
        .position(|k| k.eq_ignore_ascii_case(name))
        .or_else(|| {
            let wanted = normalize(name);
            KEY_NAMES.iter().position(|k| normalize(k) == wanted)
        })
}

fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn function_code(name: &str) -> Option<[u8; 4]> {
    if name.eq_ignore_ascii_case("default") || name == "默认" || name.is_empty() {
        return Some([0, 0, 0, 0]);
    }
    if let Some((_, code)) = FUNCTIONS.iter().find(|(n, _)| *n == name) {
        return Some(*code);
    }
    if let Some((_, code)) = FUNCTIONS.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
        return Some(*code);
    }
    let wanted = normalize(name);
    let mut found = FUNCTIONS
        .iter()
        .filter(|(n, _)| normalize(n) == wanted)
        .map(|(_, code)| *code);
    let first = found.next()?;
    Some(first)
}

pub fn function_name(code: [u8; 4]) -> Option<&'static str> {
    if code == [0, 0, 0, 0] {
        return Some("默认");
    }
    FUNCTIONS.iter().find(|(_, c)| *c == code).map(|(n, _)| *n)
}

pub fn parse_hex(value: &str) -> Option<[u8; 4]> {
    let s = value
        .trim()
        .trim_start_matches("0x")
        .replace([' ', '_', '-'], "");
    if s.len() != 8 {
        return None;
    }
    let mut out = [0u8; 4];
    for (i, chunk) in s.as_bytes().chunks(2).enumerate() {
        out[i] = u8::from_str_radix(std::str::from_utf8(chunk).ok()?, 16).ok()?;
    }
    Some(out)
}

pub fn parse_color(value: &str) -> Option<[u8; 3]> {
    let s = value.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let mut out = [0u8; 3];
    for (i, chunk) in s.as_bytes().chunks(2).enumerate() {
        out[i] = u8::from_str_radix(std::str::from_utf8(chunk).ok()?, 16).ok()?;
    }
    Some(out)
}

pub const KEY_NAMES: [&str; KEY_COUNT] = [
    "Esc",
    "backquote",
    "Tab",
    "Caps",
    "Left_Shift",
    "Left_Ctrl",
    "F1",
    "one",
    "Q",
    "A",
    "Z",
    "Left_Win",
    "F2",
    "two",
    "W",
    "S",
    "X",
    "Left_Alt",
    "F3",
    "three",
    "E",
    "D",
    "C",
    "space1",
    "F4",
    "four",
    "R",
    "F",
    "V",
    "space2",
    "F5",
    "five",
    "T",
    "G",
    "B",
    "Space",
    "F6",
    "six",
    "Y",
    "H",
    "N",
    "space3",
    "F7",
    "seven",
    "U",
    "J",
    "M",
    "space4",
    "F8",
    "eight",
    "I",
    "K",
    "comma",
    "Right_Alt",
    "F9",
    "nine",
    "O",
    "L",
    "dot",
    "Fn",
    "F10",
    "zero",
    "P",
    "semicolon",
    "slash",
    "Right_Ctrl",
    "F11",
    "transverse",
    "left_bracket",
    "singlequotes",
    "space5",
    "space6",
    "F12",
    "equal",
    "right_bracket",
    "space7",
    "space8",
    "space9",
    "Delete",
    "Backspace",
    "backslash",
    "Enter",
    "Right_Shift",
    "left",
    "space10",
    "space11",
    "space12",
    "space13",
    "up",
    "down",
    "Home",
    "Num",
    "num_seven",
    "num_four",
    "num_one",
    "right",
    "End",
    "num_divide",
    "num_eight",
    "num_five",
    "num_two",
    "num_zero",
    "PgUp",
    "num_multiply",
    "num_nine",
    "num_six",
    "num_three",
    "num_dot",
    "PgDn",
    "num_subtract",
    "num_add",
    "space14",
    "num_Enter",
];

/// Key/function codes from the official M HUB web bundle (`keyboard-functions.json`).
pub const FUNCTIONS: &[(&str, [u8; 4])] = &[
    ("Esc", [0, 0, 0, 41]),
    ("F1", [0, 0, 0, 58]),
    ("F2", [0, 0, 0, 59]),
    ("F3", [0, 0, 0, 60]),
    ("F4", [0, 0, 0, 61]),
    ("F5", [0, 0, 0, 62]),
    ("F6", [0, 0, 0, 63]),
    ("F7", [0, 0, 0, 64]),
    ("F8", [0, 0, 0, 65]),
    ("F9", [0, 0, 0, 66]),
    ("F10", [0, 0, 0, 67]),
    ("F11", [0, 0, 0, 68]),
    ("F12", [0, 0, 0, 69]),
    ("Print", [0, 0, 0, 70]),
    ("Scroll", [0, 0, 0, 71]),
    ("Pause", [0, 0, 0, 72]),
    ("` ～", [0, 0, 0, 53]),
    ("1 !", [0, 0, 0, 30]),
    ("2 @", [0, 0, 0, 31]),
    ("3 #", [0, 0, 0, 32]),
    ("4 $", [0, 0, 0, 33]),
    ("5 %", [0, 0, 0, 34]),
    ("6 ^", [0, 0, 0, 35]),
    ("7 &", [0, 0, 0, 36]),
    ("8 *", [0, 0, 0, 37]),
    ("9 (", [0, 0, 0, 38]),
    ("0 )", [0, 0, 0, 39]),
    ("- _", [0, 0, 0, 45]),
    ("= +", [0, 0, 0, 46]),
    ("Backspace", [0, 0, 0, 42]),
    ("Insert", [0, 0, 0, 73]),
    ("Home", [0, 0, 0, 74]),
    ("PgUp", [0, 0, 0, 75]),
    ("Num Lock", [0, 0, 0, 83]),
    ("Num /", [0, 0, 0, 84]),
    ("Num *", [0, 0, 0, 85]),
    ("Num -", [0, 0, 0, 86]),
    ("Tab", [0, 0, 0, 43]),
    ("Q", [0, 0, 0, 20]),
    ("W", [0, 0, 0, 26]),
    ("E", [0, 0, 0, 8]),
    ("R", [0, 0, 0, 21]),
    ("T", [0, 0, 0, 23]),
    ("Y", [0, 0, 0, 28]),
    ("U", [0, 0, 0, 24]),
    ("I", [0, 0, 0, 12]),
    ("O", [0, 0, 0, 18]),
    ("P", [0, 0, 0, 19]),
    ("[ {", [0, 0, 0, 47]),
    ("] }", [0, 0, 0, 48]),
    ("\\ |", [0, 0, 0, 49]),
    ("Delete", [0, 0, 0, 76]),
    ("End", [0, 0, 0, 77]),
    ("PgDn", [0, 0, 0, 78]),
    ("Num 7", [0, 0, 0, 95]),
    ("Num 8", [0, 0, 0, 96]),
    ("Num 9", [0, 0, 0, 97]),
    ("Num +", [0, 0, 0, 87]),
    ("Caps", [0, 0, 0, 57]),
    ("A", [0, 0, 0, 4]),
    ("S", [0, 0, 0, 22]),
    ("D", [0, 0, 0, 7]),
    ("F", [0, 0, 0, 9]),
    ("G", [0, 0, 0, 10]),
    ("H", [0, 0, 0, 11]),
    ("J", [0, 0, 0, 13]),
    ("K", [0, 0, 0, 14]),
    ("L", [0, 0, 0, 15]),
    ("; :", [0, 0, 0, 51]),
    ("‘ ”", [0, 0, 0, 52]),
    ("Enter", [0, 0, 0, 40]),
    ("Num 4", [0, 0, 0, 92]),
    ("Num 5", [0, 0, 0, 93]),
    ("Num 6", [0, 0, 0, 94]),
    ("Left Shift", [0, 2, 0, 0]),
    ("Z", [0, 0, 0, 29]),
    ("X", [0, 0, 0, 27]),
    ("C", [0, 0, 0, 6]),
    ("V", [0, 0, 0, 25]),
    ("B", [0, 0, 0, 5]),
    ("N", [0, 0, 0, 17]),
    ("M", [0, 0, 0, 16]),
    (", <", [0, 0, 0, 54]),
    (". >", [0, 0, 0, 55]),
    ("/ ?", [0, 0, 0, 56]),
    ("Right Shift", [0, 32, 0, 0]),
    ("↑", [0, 0, 0, 82]),
    ("Num 1", [0, 0, 0, 89]),
    ("Num 2", [0, 0, 0, 90]),
    ("Num 3", [0, 0, 0, 91]),
    ("Num Enter", [0, 0, 0, 88]),
    ("Left Ctrl", [0, 1, 0, 0]),
    ("Left Win", [0, 8, 0, 0]),
    ("Left Alt", [0, 4, 0, 0]),
    ("Space", [0, 0, 0, 44]),
    ("Right Alt", [0, 64, 0, 0]),
    ("Right Win", [0, 128, 0, 0]),
    ("Menu", [0, 0, 0, 101]),
    ("Right Ctrl", [0, 16, 0, 0]),
    ("←", [0, 0, 0, 80]),
    ("↓", [0, 0, 0, 81]),
    ("→", [0, 0, 0, 79]),
    ("Num 0", [0, 0, 0, 98]),
    ("Num Del", [0, 0, 0, 99]),
    ("keyboard.left", [1, 1, 1, 0]),
    ("keyboard.right", [1, 2, 1, 0]),
    ("keyboard.mid", [1, 3, 1, 0]),
    ("keyboard.mForward", [1, 5, 1, 0]),
    ("keyboard.mRetreat", [1, 4, 1, 0]),
    ("keyboard.scrollUp", [1, 8, 1, 0]),
    ("keyboard.scrollDown", [1, 9, 1, 0]),
    ("mouse.playPause", [2, 0, 0, 205]),
    ("mouse.silence", [2, 0, 0, 226]),
    ("mouse.stopPlaying", [2, 0, 0, 183]),
    ("mouse.previousSong", [2, 0, 0, 182]),
    ("mouse.nextSong", [2, 0, 0, 181]),
    ("mouse.volumeUp", [2, 0, 0, 233]),
    ("mouse.volumeDown", [2, 0, 0, 234]),
    ("mouse.zoomOut", [0, 1, 45, 0]),
    ("mouse.zoomIn", [0, 1, 46, 0]),
    ("mouse.resetting", [0, 1, 39, 0]),
    ("mouse.recover", [0, 1, 28, 0]),
    ("mouse.repeal", [0, 1, 29, 0]),
    ("mouse.selectAll", [0, 1, 4, 0]),
    ("mouse.new", [0, 1, 17, 0]),
    ("mouse.copy", [0, 1, 6, 0]),
    ("mouse.cut", [0, 1, 27, 0]),
    ("mouse.paste", [0, 1, 25, 0]),
    ("mouse.save", [0, 1, 22, 0]),
    ("mouse.open", [0, 1, 18, 0]),
    ("mouse.newItem", [0, 1, 23, 0]),
    ("mouse.closeItem", [0, 1, 26, 0]),
    ("keyboard.retreat", [0, 4, 80, 0]),
    ("keyboard.forward", [0, 4, 79, 0]),
    ("mouse.taskbar", [0, 8, 43, 0]),
    ("mouse.openNarrative", [0, 9, 88, 0]),
    ("mouse.loopApplication", [0, 8, 23, 0]),
    ("mouse.actionCenter", [0, 8, 4, 0]),
    ("mouse.fileExplorer", [0, 8, 8, 0]),
    ("mouse.winSettingsCenter", [0, 8, 12, 0]),
    ("keyboard.lockComputer", [0, 8, 15, 0]),
    ("mouse.projectToOtherDevices", [0, 8, 14, 0]),
    ("mouse.jumpToTray", [0, 8, 5, 0]),
    ("mouse.launchXboxGameBar", [0, 8, 10, 0]),
    ("mouse.operation", [0, 8, 21, 0]),
    ("mouse.search", [0, 8, 22, 0]),
    ("mouse.displaySetting", [0, 8, 24, 0]),
    ("mouse.simpleMenu", [0, 8, 27, 0]),
    ("mouse.emojiBox", [0, 8, 55, 0]),
    ("mouse.startMenu", [0, 1, 0, 41]),
    ("keyboard.conversionWindow", [0, 4, 43, 0]),
    ("keyboard.closeWindow", [0, 4, 61, 0]),
    ("mouse.endApplication", [0, 4, 61, 0]),
    ("mouse.switchNextApplication", [0, 4, 41, 0]),
    ("keyboard.browserHome", [2, 0, 2, 35]),
    ("keyboard.calculator", [2, 0, 1, 146]),
    ("keyboard.email", [2, 0, 1, 138]),
    ("keyboard.myComputer", [2, 0, 1, 148]),
    ("keyboard.favorites", [2, 0, 2, 42]),
    ("keyboard.showDesktop", [0, 8, 7, 0]),
    ("keyboard.windowsSecurity", [0, 5, 76, 0]),
    ("mouse.taskManager", [0, 3, 41, 0]),
    ("mouse.screenBrightUp", [2, 0, 0, 111]),
    ("mouse.screenBrightDown", [2, 0, 0, 112]),
    ("keyboard.fnLayer", [13, 0, 0, 0]),
    ("keyboard.fn2Layer", [13, 1, 0, 0]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_the_k99_v2_product_name() {
        assert!(is_k99_v2("BY Tech K99 V2"));
        assert!(is_k99_v2("2.4G Wireless Receiver-K99_V2"));
        assert!(!is_k99_v2("MCHOSE K99 V3"));
    }

    #[test]
    fn key_names_and_function_codes_agree() {
        assert_eq!(KEY_NAMES.len(), KEY_COUNT);
        assert_eq!(function_code("A"), Some([0, 0, 0, 4]));
        assert_eq!(function_code("a"), Some([0, 0, 0, 4]));
        assert_eq!(function_code("left shift"), Some([0, 2, 0, 0]));
        assert_eq!(function_code("default"), Some([0, 0, 0, 0]));
        assert_eq!(function_name([0, 0, 0, 4]), Some("A"));
        assert_eq!(key_index("A"), Some(9));
        assert_eq!(key_index("a"), Some(9));
    }

    #[test]
    fn parses_colors_and_raw_codes() {
        assert_eq!(parse_color("#ff8000"), Some([0xff, 0x80, 0x00]));
        assert_eq!(parse_color("00FF00"), Some([0, 0xff, 0]));
        assert!(parse_color("12345").is_none());
        assert_eq!(parse_hex("00000004"), Some([0, 0, 0, 4]));
        assert_eq!(parse_hex("0x00_02_00_00"), Some([0, 2, 0, 0]));
        assert!(parse_hex("123").is_none());
    }

    #[test]
    fn light_slots_match_the_official_layout() {
        assert_eq!(Performance::light_slot(1), Some(58));
        assert_eq!(Performance::light_slot(2), Some(60));
        assert_eq!(Performance::light_slot(5), Some(66));
        assert_eq!(Performance::light_slot(7), Some(70));
        assert_eq!(Performance::light_slot(13), Some(82));
        assert_eq!(Performance::light_slot(15), Some(84));
        assert_eq!(Performance::light_slot(17), Some(90));
        assert_eq!(Performance::light_slot(21), None);
        assert_eq!(Light::color_offset(1), Some(21));
        assert_eq!(Light::color_offset(13), Some(273));
    }

    #[test]
    fn write_payloads_fit_the_feature_report() {
        let layer = KeyLayer::from_raw(0, vec![0; KEY_DATA_LEN]).unwrap();
        let mut payload = vec![0x03, 0, 0, 1, 0, 0xf8, 1];
        payload.extend_from_slice(layer.raw());
        payload.extend_from_slice(&[0; 58]);
        payload.extend_from_slice(&[0x5a, 0xa5]);
        assert_eq!(payload.len(), PAYLOAD_LEN);

        let light = Light::from_raw(vec![0; LIGHT_LEN]).unwrap();
        let mut payload = vec![0x0a, 0, 0, 1, 0, 0, 2];
        payload.extend_from_slice(light.raw());
        payload.extend_from_slice(&[0; 16]);
        payload.extend_from_slice(&[0x5a, 0xa5, 0, 0, 0, 0]);
        assert_eq!(payload.len(), PAYLOAD_LEN);
    }

    #[test]
    fn decodes_the_packed_speed_nibble_in_either_order() {
        let mut perf = Performance::from_raw(vec![0; PERF_LEN]).unwrap();
        perf.data[59] = 0x37; // speed 3, multi 7
        assert_eq!(perf.speed(1), 3);
        assert_eq!(perf.multi_color(1), 7);
        perf.data[59] = 0x73; // official read layout
        assert_eq!(perf.speed(1), 3);
        assert_eq!(perf.multi_color(1), 7);
        perf.set_speed(1, 4).unwrap();
        assert_eq!(perf.speed(1), 4);
        assert_eq!(perf.multi_color(1), 7);
    }
}

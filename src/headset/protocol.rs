//! MCHOSE BLK headset protocol.
//!
//! BLK-family headsets (V9 PRO and siblings) expose two vendor reports:
//!
//! - `0x55` output/input, 63 data bytes: battery (`101`) and audio mode
//!   (`17` query, `33` set).
//! - `0xAA` feature, 63 data bytes: firmware version (`1`, target `0` =
//!   headset, `1` = receiver).
//!
//! Command bytes and layouts come from the official M HUB web frontend. The
//! report ID is part of the hidraw buffer for both reads and writes.

use crate::hidraw::HidRaw;
use std::io;
use std::thread::sleep;
use std::time::{Duration, Instant};

pub const REPORT_ID: u8 = 0x55;
pub const FIRMWARE_REPORT_ID: u8 = 0xAA;
pub const REPORT_LEN: usize = 63;

pub const BATTERY_COMMAND: u8 = 101;
pub const AUDIO_MODE_QUERY: u8 = 17;
pub const AUDIO_MODE_SET: u8 = 33;
pub const FIRMWARE_DEVICE: u8 = 0;
pub const FIRMWARE_RECEIVER: u8 = 1;

/// id, Chinese label, protocol value.
pub const AUDIO_MODES: &[(&str, &str, u8)] = &[
    ("game1", "游戏模式1", 0),
    ("game2", "游戏模式2", 1),
    ("music", "音乐模式", 2),
];

#[derive(Clone, Copy)]
pub struct Battery {
    pub percent: u8,
    pub status: u8,
}

impl Battery {
    pub fn asleep(self) -> bool {
        self.status == 26
    }

    pub fn charging(self) -> bool {
        matches!(self.status, 3 | 4)
    }

    /// Same status codes as the official HUB.
    pub fn status_text(self) -> &'static str {
        match self.status {
            3 => "充电中",
            4 => "已充满",
            2 => "放电中",
            26 => "休眠",
            _ => "",
        }
    }
}

fn request(h: &HidRaw, command: u8, args: &[u8]) -> io::Result<Vec<u8>> {
    let mut last = Vec::new();
    for attempt in 0..3 {
        send(h, command, args)?;
        let deadline = Instant::now() + Duration::from_millis(1000);
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            let mut buf = [0u8; REPORT_LEN + 1];
            match h.read_report(&mut buf, left) {
                Ok(n) => {
                    let data = payload(&buf[..n]);
                    if data.first() == Some(&command) {
                        return Ok(data.to_vec());
                    }
                    last = buf[..n].to_vec();
                }
                Err(e) if e.kind() == io::ErrorKind::TimedOut => break,
                Err(e) => return Err(e),
            }
        }
        sleep(Duration::from_millis(120 * (attempt + 1)));
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "耳机没有回复命令 0x{command:02x}（最后收到: {}）",
            crate::util::hex(&last)
        ),
    ))
}

fn send(h: &HidRaw, command: u8, args: &[u8]) -> io::Result<()> {
    let mut buf = [0u8; REPORT_LEN + 1];
    buf[0] = REPORT_ID;
    buf[1] = command;
    let n = args.len().min(REPORT_LEN - 1);
    buf[2..2 + n].copy_from_slice(&args[..n]);
    h.write_report(&buf)
}

/// Strip the hidraw report ID. Input reports carry it on Linux, while the
/// web frontend's input events do not.
fn payload(buf: &[u8]) -> &[u8] {
    if buf.first() == Some(&REPORT_ID) {
        &buf[1..]
    } else {
        buf
    }
}

pub fn parse_battery(report: &[u8]) -> Option<Battery> {
    let data = payload(report);
    if data.first() != Some(&BATTERY_COMMAND) || data.len() < 3 {
        return None;
    }
    Some(Battery {
        percent: data[1],
        status: data[2],
    })
}

pub fn read_battery(h: &HidRaw) -> io::Result<Battery> {
    let data = request(h, BATTERY_COMMAND, &[1])?;
    parse_battery(&data)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "耳机电量回复长度不对"))
}

pub fn parse_audio_mode(report: &[u8]) -> Option<u8> {
    let data = payload(report);
    if data.first() != Some(&AUDIO_MODE_QUERY) || data.len() < 2 {
        return None;
    }
    let mode = data[1];
    mode_value(mode)
}

pub fn read_audio_mode(h: &HidRaw) -> io::Result<u8> {
    let data = request(h, AUDIO_MODE_QUERY, &[])?;
    parse_audio_mode(&data)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "耳机音效模式回复不对"))
}

pub fn set_audio_mode(h: &HidRaw, mode: u8) -> io::Result<()> {
    if mode_value(mode).is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("音效模式 {mode} 非法"),
        ));
    }
    send(h, AUDIO_MODE_SET, &[1, mode])?;
    for _ in 0..6 {
        sleep(Duration::from_millis(120));
        if read_audio_mode(h)? == mode {
            return Ok(());
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "耳机没有保存音效模式（回读不一致）",
    ))
}

/// Feature report `0xAA`: `[1, target, v0, v1, v2, v3, ...]`.
pub fn parse_firmware(report: &[u8]) -> Option<String> {
    let data = if report.first() == Some(&FIRMWARE_REPORT_ID) {
        &report[1..]
    } else {
        report
    };
    if data.first() != Some(&1) || data.len() < 5 {
        return None;
    }
    Some(format!("{}{}{}{}", data[1], data[2], data[3], data[4]))
}

pub fn read_firmware(h: &HidRaw, target: u8) -> io::Result<String> {
    let mut out = [0u8; REPORT_LEN + 1];
    out[0] = FIRMWARE_REPORT_ID;
    out[1] = 1;
    out[2] = target;
    h.set_feature(&out)?;
    sleep(Duration::from_millis(300));
    let mut buf = [0u8; REPORT_LEN + 1];
    buf[0] = FIRMWARE_REPORT_ID;
    let n = h.get_feature(&mut buf)?;
    parse_firmware(&buf[..n])
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "耳机固件版本回复不对"))
}

pub fn mode_value(id: u8) -> Option<u8> {
    AUDIO_MODES
        .iter()
        .any(|(_, _, value)| *value == id)
        .then_some(id)
}

/// Accept the CLI id, the Chinese label, a spaced variant, or the raw number.
pub fn audio_mode(value: &str) -> Option<u8> {
    let wanted = value
        .trim()
        .to_ascii_lowercase()
        .replace([' ', '-', '_'], "");
    AUDIO_MODES
        .iter()
        .find(|(id, label, _)| normalized(id) == wanted || label.replace(' ', "") == value.trim())
        .map(|(_, _, mode)| *mode)
        .or_else(|| value.trim().parse::<u8>().ok().and_then(mode_value))
}

fn normalized(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn mode_label(mode: u8) -> &'static str {
    AUDIO_MODES
        .iter()
        .find(|(_, _, value)| *value == mode)
        .map(|(_, label, _)| *label)
        .unwrap_or("未知")
}

pub fn mode_id(mode: u8) -> &'static str {
    AUDIO_MODES
        .iter()
        .find(|(_, _, value)| *value == mode)
        .map(|(id, _, _)| *id)
        .unwrap_or("unknown")
}

pub fn firmware_text(device: &str, receiver: &str) -> String {
    match (device.is_empty(), receiver.is_empty()) {
        (true, true) => "未知".into(),
        (false, true) => format!("耳机 {device}"),
        (true, false) => format!("接收器 {receiver}"),
        (false, false) => format!("耳机 {device} · 接收器 {receiver}"),
    }
}

/// Product name from the HID name string, e.g.
/// "C-Media Electronics Inc MCHOSE V9 PRO" -> "V9 PRO".
pub fn device_name(hid_name: &str) -> String {
    let upper = hid_name.to_ascii_uppercase();
    if let Some(pos) = upper.find("MCHOSE") {
        let rest = hid_name[pos + 6..].trim();
        if !rest.is_empty() {
            return rest.to_string();
        }
    }
    "MCHOSE 耳机".into()
}

pub fn is_headset_node(node: &crate::hidraw::Node) -> bool {
    node.vid == 0x291d
        && node.pid == 0x385d
        && node.name.to_ascii_uppercase().contains("MCHOSE")
        && crate::hidraw::has_headset_collection(&node.descriptor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_battery_with_and_without_report_id() {
        let b = parse_battery(&[0x55, BATTERY_COMMAND, 85, 3]).unwrap();
        assert_eq!(b.percent, 85);
        assert!(b.charging());
        assert!(!b.asleep());
        assert_eq!(
            parse_battery(&[BATTERY_COMMAND, 20, 26]).unwrap().status,
            26
        );
        assert!(parse_battery(&[0x55, BATTERY_COMMAND, 85]).is_none());
    }

    #[test]
    fn parses_audio_mode() {
        assert_eq!(parse_audio_mode(&[0x55, AUDIO_MODE_QUERY, 2]), Some(2));
        assert_eq!(parse_audio_mode(&[AUDIO_MODE_QUERY, 0]), Some(0));
        assert_eq!(parse_audio_mode(&[0x55, AUDIO_MODE_QUERY, 9]), None);
    }

    #[test]
    fn accepts_audio_mode_names_and_numbers() {
        assert_eq!(audio_mode("game1"), Some(0));
        assert_eq!(audio_mode("游戏模式2"), Some(1));
        assert_eq!(audio_mode("music"), Some(2));
        assert_eq!(audio_mode("2"), Some(2));
        assert_eq!(audio_mode("movie"), None);
    }

    #[test]
    fn parses_firmware_feature_reports() {
        assert_eq!(
            parse_firmware(&[0xAA, 1, 0, 0, 2, 9]).as_deref(),
            Some("0029")
        );
        assert_eq!(parse_firmware(&[1, 0, 0, 0, 8]).as_deref(), Some("0008"));
        assert!(parse_firmware(&[0xAA, 1]).is_none());
    }

    #[test]
    fn extracts_the_product_name() {
        assert_eq!(
            device_name("C-Media Electronics Inc MCHOSE V9 PRO"),
            "V9 PRO"
        );
        assert_eq!(device_name("MCHOSE S9 PRO"), "S9 PRO");
        assert_eq!(device_name("C-Media USB Audio"), "MCHOSE 耳机");
    }

    #[test]
    fn formats_firmware_text() {
        assert_eq!(firmware_text("", ""), "未知");
        assert_eq!(firmware_text("0029", ""), "耳机 0029");
        assert_eq!(firmware_text("0029", "0008"), "耳机 0029 · 接收器 0008");
    }
}

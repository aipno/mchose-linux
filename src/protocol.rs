//! MCHOSE vendor HID protocol: feature reports 0x11 (20 bytes) and 0x12
//! (64 bytes), payload XOR 0xFF, no checksum. See docs/PROTOCOL.md.

use crate::hidraw::HidRaw;
use std::io;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant};

pub const SHORT: u8 = 0x11;
pub const LONG: u8 = 0x12;
pub const CONFIG_LEN: usize = 63;

/// The mouse stops answering when hammered. Keep a process-wide floor between
/// transactions; retrying faster makes it worse.
const MIN_GAP: Duration = Duration::from_millis(25);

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

pub fn payload_len(report: u8) -> usize {
    match report {
        SHORT => 20,
        _ => 64,
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Send one frame. `body[0]` is the command; all bytes go out inverted.
pub fn send(dev: &HidRaw, report: u8, body: &[u8]) -> io::Result<()> {
    let len = payload_len(report);
    assert!(body.len() <= len, "command body longer than the report");
    let mut buf = vec![0xFFu8; len + 1];
    buf[0] = report;
    for (i, b) in body.iter().enumerate() {
        buf[1 + i] = b ^ 0xFF;
    }
    pace();
    dev.set_feature(&buf)
}

/// Send a frame and return the decoded payload. Retries while the echoed
/// command byte does not match. A zero payload is returned as-is; callers
/// decide whether that means "wake up" or "channel wedged".
pub fn exchange(dev: &HidRaw, report: u8, body: &[u8]) -> io::Result<Vec<u8>> {
    let len = payload_len(report);
    let command = body[0];
    let mut last = Vec::new();
    for attempt in 0..6 {
        send(dev, report, body)?;
        sleep(Duration::from_millis(80 + attempt * 20));
        let mut buf = vec![0u8; len + 1];
        buf[0] = report;
        pace();
        let n = dev.get_feature(&mut buf)?.max(2).min(buf.len());
        last = buf[..n].to_vec();
        if (last[1] ^ 0xFF) == command {
            return Ok(last[2..].iter().map(|b| b ^ 0xFF).collect());
        }
        sleep(Duration::from_millis(80 * (attempt + 1)));
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "no reply to 0x{report:02x} 0x{command:02x} (last: {})",
            hex(&last)
        ),
    ))
}

fn request_nonzero(dev: &HidRaw, report: u8, body: &[u8]) -> io::Result<Vec<u8>> {
    let mut last = Vec::new();
    for attempt in 0..6 {
        let d = exchange(dev, report, body)?;
        if d.iter().any(|b| *b != 0) {
            return Ok(d);
        }
        last = d;
        sleep(Duration::from_millis(150 + 100 * attempt));
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "empty reply to 0x{report:02x} 0x{:02x} (last: {})",
            body[0],
            hex(&last)
        ),
    ))
}

fn u16le(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn put_u16le(b: &mut [u8], at: usize, v: u16) {
    b[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

// ---------------------------------------------------------------- identity

#[derive(Debug, Clone, Copy)]
pub struct Identity {
    pub vid: u16,
    pub pid: u16,
    pub firmware: u32,
    pub connect_mode: u8,
    pub connected: bool,
    pub battery: u8,
    pub charging: u8,
}

/// Read `0x11 0x06`. The first exchange after the mouse has been idle comes
/// back with the fields zeroed even though the frame is otherwise valid, so
/// wake it and ask again.
pub fn identity(dev: &HidRaw) -> io::Result<Identity> {
    let mut last = Vec::new();
    for attempt in 0..8 {
        let d = exchange(dev, SHORT, &[0x06])?;
        if d.len() >= 11 && u16le(&d, 0) != 0 {
            let flags = d[8];
            return Ok(Identity {
                vid: u16le(&d, 0),
                pid: u16le(&d, 2),
                firmware: u32::from_le_bytes([d[4], d[5], d[6], d[7]]),
                connect_mode: flags & 0b0000_0111,
                connected: flags & 0b0000_1000 != 0,
                battery: d[9],
                charging: d[10],
            });
        }
        last = d;
        sleep(Duration::from_millis(150 + attempt * 50));
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "the receiver answered an empty identity ({}). Is the mouse awake and paired?",
            hex(&last)
        ),
    ))
}

/// Read `0x11 0x04`, the firmware version string.
pub fn version_string(dev: &HidRaw) -> io::Result<String> {
    let d = request_nonzero(dev, SHORT, &[0x04])?;
    if d.is_empty() {
        return Ok(String::new());
    }
    let n = (d[0] as usize).min(d.len() - 1);
    Ok(String::from_utf8_lossy(&d[1..1 + n])
        .trim_end_matches('\0')
        .to_string())
}

// ------------------------------------------------------------------ config

/// The 63-byte body shared by read `0x12 0x67` and write `0x12 0x57`.
/// Kept raw so a read-modify-write never drops a field this tool does not model.
#[derive(Clone, PartialEq)]
pub struct Config {
    pub body: [u8; CONFIG_LEN],
}

pub const DPI_STAGES: usize = 6;

impl Config {
    /// Read the live config. The first reply after idle can be all zeroes;
    /// retry rather than report a wiped mouse. Read-only: never switches the
    /// profile here, because that would change settings as a side effect.
    pub fn read(dev: &HidRaw) -> io::Result<Self> {
        for attempt in 0..6 {
            let d = exchange(dev, LONG, &[0x67])?;
            if d.len() >= CONFIG_LEN && d[..CONFIG_LEN].iter().any(|b| *b != 0) {
                let mut body = [0u8; CONFIG_LEN];
                body.copy_from_slice(&d[..CONFIG_LEN]);
                return Ok(Self { body });
            }
            sleep(Duration::from_millis(200 + attempt * 100));
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the config channel keeps answering zeroes; unplug and replug the receiver",
        ))
    }

    /// Write the whole block with `0x12 0x57`.
    pub fn write(&self, dev: &HidRaw) -> io::Result<()> {
        let mut frame = Vec::with_capacity(CONFIG_LEN + 1);
        frame.push(0x57);
        frame.extend_from_slice(&self.body);
        send(dev, LONG, &frame)
    }

    /// Byte 3 flips on its own when the active DPI stage changes, and the
    /// sensor byte's low two bits carry the LOD index on the K7. Ignore both
    /// when comparing a read-back.
    pub fn matches(&self, other: &Self) -> bool {
        for (i, (a, b)) in self.body.iter().zip(other.body.iter()).enumerate() {
            if i == 3 {
                continue;
            }
            if i == 17 {
                if a & !0x03 != b & !0x03 {
                    return false;
                }
                continue;
            }
            if a != b {
                return false;
            }
        }
        true
    }

    pub fn diff(&self, other: &Self) -> String {
        self.body
            .iter()
            .zip(other.body.iter())
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, (a, b))| format!("[{i}] {a:02x}->{b:02x}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn profile(&self) -> u8 {
        self.body[0]
    }

    /// Active DPI stage (low nibble of byte 1). On the K7 this and byte 2
    /// move together when a stage is selected.
    pub fn dpi_index(&self) -> u8 {
        self.body[1] & 0x0F
    }
    /// The other DPI-stage nibble, passed to `0x11 0x40` as its first index.
    pub fn usb_dpi_index(&self) -> u8 {
        self.body[2] & 0x0F
    }
    /// Live report-rate index. Confirmed on the K7 by the 0x13 push byte 6.
    pub fn rate_index(&self) -> u8 {
        self.body[2] >> 4
    }

    pub fn dpi(&self, stage: usize) -> u16 {
        u16le(&self.body, 4 + stage * 2)
    }
    pub fn set_dpi(&mut self, stage: usize, value: u16) {
        put_u16le(&mut self.body, 4 + stage * 2, value);
        put_u16le(&mut self.body, 51 + stage * 2, value);
    }
    pub fn dpi_values(&self) -> [u16; DPI_STAGES] {
        std::array::from_fn(|i| self.dpi(i))
    }

    pub fn enabled_stages(&self) -> u8 {
        self.body[16]
    }
    pub fn set_enabled_stages(&mut self, n: u8) {
        self.body[16] = n.min(DPI_STAGES as u8);
    }
    pub fn sensor(&self) -> u8 {
        self.body[17]
    }
    pub fn debounce_ms(&self) -> u8 {
        self.body[18]
    }
    pub fn set_debounce_ms(&mut self, ms: u8) {
        self.body[18] = ms;
    }
    pub fn sleep_minutes(&self) -> u8 {
        self.body[19]
    }
    pub fn set_sleep_minutes(&mut self, minutes: u8) {
        self.body[19] = minutes;
    }
    pub fn rotate(&self) -> u8 {
        self.body[49]
    }
}

// ------------------------------------------------------------- write paths

/// `0x11 0x40`: six X-axis DPI stages plus the active indices.
pub fn write_dpi(dev: &HidRaw, cfg: &Config, usb_index: u8, g_index: u8) -> io::Result<()> {
    let mut body = Vec::with_capacity(17);
    body.extend_from_slice(&[0x40, usb_index, g_index, cfg.body[3]]);
    for stage in 0..DPI_STAGES {
        body.extend_from_slice(&cfg.dpi(stage).to_le_bytes());
    }
    body.push(cfg.enabled_stages());
    send(dev, SHORT, &body)
}

/// `0x11 0x41`: wired and wireless report-rate indices.
pub fn write_rate(dev: &HidRaw, wired: u8, wireless: u8) -> io::Result<()> {
    send(dev, SHORT, &[0x41, wired, wireless])
}

/// `0x11 0x43`.
pub fn write_debounce(dev: &HidRaw, ms: u8) -> io::Result<()> {
    send(dev, SHORT, &[0x43, ms])
}

/// `0x11 0x0A`.
pub fn write_sleep(dev: &HidRaw, minutes: u8) -> io::Result<()> {
    send(dev, SHORT, &[0x0A, u8::from(minutes > 0), minutes])
}

/// `0x11 0x58`.
pub fn select_profile(dev: &HidRaw, profile: u8) -> io::Result<()> {
    send(dev, SHORT, &[0x58, profile])
}

/// `0x11 0x42`. LOD is write-only; the three performance flags are echoed in
/// the config block's sensor byte, so preserve the bits we can see.
pub fn write_lod(dev: &HidRaw, cfg: &Config, lod_index: u8) -> io::Result<()> {
    let sensor = cfg.sensor();
    let ripple = (sensor >> 2) & 1;
    let angle = (sensor >> 3) & 1;
    let motion = (sensor >> 4) & 1;
    let rotate_open = u8::from(cfg.rotate() != 0);
    send(
        dev,
        SHORT,
        &[
            0x42,
            lod_index,
            ripple,
            angle,
            motion,
            0,
            0,
            0,
            rotate_open,
            cfg.rotate(),
        ],
    )
}

/// Read back until the block matches, allowing the bytes the mouse owns.
pub fn confirm(dev: &HidRaw, wanted: &Config) -> io::Result<Config> {
    let mut last = None;
    for attempt in 0..6 {
        sleep(Duration::from_millis(120 + attempt * 60));
        let got = Config::read(dev)?;
        if got.matches(wanted) {
            return Ok(got);
        }
        last = Some(got);
    }
    let diff = last.as_ref().map(|c| wanted.diff(c)).unwrap_or_default();
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!("the mouse did not take the change ({diff})"),
    ))
}

/// The rate write only moves byte 2 on the K7; byte 1 stays at the value the
/// mouse booted with. Verify the nibble that actually changes.
pub fn confirm_rate(dev: &HidRaw, index: u8) -> io::Result<Config> {
    let mut last = None;
    for attempt in 0..6 {
        sleep(Duration::from_millis(120 + attempt * 60));
        let got = Config::read(dev)?;
        if got.rate_index() == index {
            return Ok(got);
        }
        last = Some(got.rate_index());
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!("rate did not take: wanted index {index}, read {:?}", last),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k7_config() -> Config {
        let mut c = Config {
            body: [0u8; CONFIG_LEN],
        };
        c.body[0] = 0;
        c.body[1] = 0x22; // active stage 2, rate index 2
        c.body[2] = 0x22;
        c.body[3] = 0x02;
        for (i, v) in [400u16, 800, 1600, 3200, 6400, 42000].iter().enumerate() {
            put_u16le(&mut c.body, 4 + i * 2, *v);
            put_u16le(&mut c.body, 51 + i * 2, *v);
        }
        c.body[16] = 6;
        c.body[17] = 0x0e;
        c.body[18] = 8;
        c.body[19] = 3;
        c
    }

    #[test]
    fn parses_a_real_k7_block() {
        let c = k7_config();
        assert_eq!(c.profile(), 0);
        assert_eq!(c.dpi_index(), 2);
        assert_eq!(c.usb_dpi_index(), 2);
        assert_eq!(c.rate_index(), 2);
        assert_eq!(c.dpi_values(), [400, 800, 1600, 3200, 6400, 42000]);
        assert_eq!(c.enabled_stages(), 6);
        assert_eq!(c.debounce_ms(), 8);
        assert_eq!(c.sleep_minutes(), 3);
    }

    #[test]
    fn round_trip_preserves_unknown_fields() {
        let mut c = k7_config();
        c.body[25] = 0xAB;
        c.set_dpi(2, 800);
        assert_eq!(c.dpi(2), 800);
        assert_eq!(u16le(&c.body, 51 + 2 * 2), 800);
        assert_eq!(c.body[25], 0xAB);
    }

    #[test]
    fn device_owned_bytes_do_not_fail_a_write() {
        let a = k7_config();
        let mut b = a.clone();
        b.body[3] = 0x00;
        b.body[17] ^= 0x03; // K7 LOD bits
        assert!(a.matches(&b));
    }

    #[test]
    fn report_lengths_follow_the_descriptor() {
        assert_eq!(payload_len(SHORT), 20);
        assert_eq!(payload_len(LONG), 64);
        assert_eq!(CONFIG_LEN + 1, 64);
    }
}

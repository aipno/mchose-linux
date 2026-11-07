//! Raw hidraw access and sysfs discovery. No hidapi, no libusb.

use std::ffi::{c_int, c_ulong};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::Duration;

const IOC_WRITE: u32 = 1;
const IOC_READ: u32 = 2;

const fn ioc(dir: u32, ty: u32, nr: u32, size: u32) -> c_ulong {
    ((dir << 30) | (size << 16) | (ty << 8) | nr) as c_ulong
}

fn set_feature_request(len: usize) -> c_ulong {
    ioc(IOC_WRITE | IOC_READ, b'H' as u32, 0x06, len as u32)
}

fn get_feature_request(len: usize) -> c_ulong {
    ioc(IOC_WRITE | IOC_READ, b'H' as u32, 0x07, len as u32)
}

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: i16,
    revents: i16,
}

const POLLIN: i16 = 0x001;

unsafe extern "C" {
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
}

pub struct HidRaw {
    file: File,
}

impl HidRaw {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = File::options().read(true).write(true).open(path)?;
        Ok(Self { file })
    }

    /// SET_REPORT(Feature). `buf[0]` is the report ID.
    pub fn set_feature(&self, buf: &[u8]) -> io::Result<()> {
        let rc = unsafe {
            ioctl(
                self.file.as_raw_fd(),
                set_feature_request(buf.len()),
                buf.as_ptr(),
            )
        };
        if rc < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// GET_REPORT(Feature). `buf[0]` is the report ID in and out.
    pub fn get_feature(&self, buf: &mut [u8]) -> io::Result<usize> {
        let rc = unsafe {
            ioctl(
                self.file.as_raw_fd(),
                get_feature_request(buf.len()),
                buf.as_mut_ptr(),
            )
        };
        if rc < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(rc as usize)
        }
    }

    /// WRITE on hidraw sends an output report. `buf[0]` is the report ID.
    pub fn write_report(&self, buf: &[u8]) -> io::Result<()> {
        (&self.file).write_all(buf)
    }

    /// READ on hidraw returns one input report. `buf[0]` is the report ID.
    /// Returns `TimedOut` when the device sends nothing within `timeout`.
    pub fn read_report(&self, buf: &mut [u8], timeout: Duration) -> io::Result<usize> {
        let mut pfd = PollFd {
            fd: self.file.as_raw_fd(),
            events: POLLIN,
            revents: 0,
        };
        let millis = timeout.as_millis().min(c_int::MAX as u128) as c_int;
        let rc = unsafe { poll(&mut pfd, 1, millis) };
        if rc < 0 {
            return Err(io::Error::last_os_error());
        }
        if rc == 0 {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "no HID input report",
            ));
        }
        (&self.file).read(buf)
    }
}

pub struct Node {
    pub dev: PathBuf,
    pub vid: u16,
    pub pid: u16,
    pub name: String,
    pub descriptor: Vec<u8>,
}

/// Every hidraw node with the cheapest fields first.
pub fn nodes() -> io::Result<Vec<Node>> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir("/sys/class/hidraw") else {
        return Ok(out);
    };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let sys = entry.path();
        let uevent = fs::read_to_string(sys.join("device/uevent")).unwrap_or_default();
        let mut vid = 0u16;
        let mut pid = 0u16;
        let mut name = String::new();
        for line in uevent.lines() {
            if let Some(id) = line.strip_prefix("HID_ID=") {
                // bus:vendor:product, hexadecimal, vendor/product zero padded.
                let mut parts = id.split(':');
                parts.next();
                vid = parts
                    .next()
                    .and_then(|v| u32::from_str_radix(v, 16).ok())
                    .unwrap_or(0) as u16;
                pid = parts
                    .next()
                    .and_then(|v| u32::from_str_radix(v, 16).ok())
                    .unwrap_or(0) as u16;
            } else if let Some(n) = line.strip_prefix("HID_NAME=") {
                name = n.trim().to_string();
            }
        }
        let descriptor = fs::read(sys.join("device/report_descriptor")).unwrap_or_default();
        out.push(Node {
            dev: PathBuf::from("/dev").join(entry.file_name()),
            vid,
            pid,
            name,
            descriptor,
        });
    }
    Ok(out)
}

/// True when the report descriptor declares usage page 0xFF01, the vendor
/// collection the mouse configuration protocol lives on.
pub fn has_config_collection(descriptor: &[u8]) -> bool {
    descriptor.windows(3).any(|w| w == [0x06, 0x01, 0xFF])
}

/// Keyboard vendor collection: usage page 0xFF00, feature report 0x06 with
/// 519 data bytes (the wired K99 V2 configuration channel).
pub fn has_keyboard_collection(descriptor: &[u8]) -> bool {
    descriptor.windows(3).any(|w| w == [0x06, 0x00, 0xFF])
        && descriptor.windows(4).any(|w| w == [0x96, 0x07, 0x02, 0xB1])
}

/// BLK headset control collection: usage page 0xFF90 output/input report
/// 0x55 (battery, audio mode) and usage page 0xFF22 feature report 0xAA
/// (firmware version).
pub fn has_headset_collection(descriptor: &[u8]) -> bool {
    descriptor.windows(3).any(|w| w == [0x06, 0x90, 0xFF])
        && descriptor.windows(2).any(|w| w == [0x85, 0x55])
        && descriptor.windows(3).any(|w| w == [0x06, 0x22, 0xFF])
        && descriptor.windows(2).any(|w| w == [0x85, 0xAA])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_collection_is_detected() {
        let descriptor = [0x06, 0x0B, 0xFF, 0xC0, 0x06, 0x01, 0xFF, 0x09, 0x01];
        assert!(has_config_collection(&descriptor));
    }

    #[test]
    fn plain_mouse_is_not_a_config_interface() {
        let descriptor = [0x05, 0x01, 0x09, 0x02, 0xA1, 0x01];
        assert!(!has_config_collection(&descriptor));
    }

    #[test]
    fn keyboard_vendor_collection_is_detected() {
        let descriptor = [
            0x06, 0x00, 0xFF, 0x09, 0x01, 0xA1, 0x01, 0x85, 0x06, 0x15, 0x00, 0x26, 0xFF, 0x00,
            0x75, 0x08, 0x95, 0x07, 0x09, 0x02, 0x81, 0x00, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x19,
            0x01, 0x29, 0x02, 0x75, 0x08, 0x96, 0x07, 0x02, 0xB1, 0x02,
        ];
        assert!(has_keyboard_collection(&descriptor));
        assert!(!has_keyboard_collection(&[0x06, 0x01, 0xFF]));
    }

    #[test]
    fn headset_vendor_collection_is_detected() {
        let descriptor = [
            0x06, 0x90, 0xFF, 0x09, 0x01, 0xA1, 0x01, 0x85, 0x55, 0x15, 0x00, 0x26, 0xFF, 0x00,
            0x75, 0x08, 0x95, 0x3F, 0x82, 0x02, 0x01, 0x09, 0x04, 0x91, 0x02, 0xC0, 0x06, 0x22,
            0xFF, 0x09, 0x01, 0xA1, 0x01, 0x85, 0xAA, 0xB2, 0x02, 0x01, 0xC0,
        ];
        assert!(has_headset_collection(&descriptor));
    }

    #[test]
    fn ioctl_sizes_match_the_usb_reports() {
        // HIDIOCSFEATURE(21) on Linux/x86_64.
        assert_eq!(set_feature_request(21), 0xC0154806);
        assert_eq!(get_feature_request(65), 0xC0414807);
    }
}

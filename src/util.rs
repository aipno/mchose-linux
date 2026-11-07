//! Small shared helpers: errors, formatting and the per-user state directory.

use std::io;
use std::path::PathBuf;

pub type R<T = ()> = Result<T, String>;

pub fn io_error(e: io::Error) -> String {
    match e.kind() {
        io::ErrorKind::PermissionDenied => format!(
            "{e}\n提示: 当前用户没有 hidraw 权限。安装 udev 规则后重新插拔设备:\n  \
              sudo install -m644 70-mchose.rules /etc/udev/rules.d/70-mchose.rules\n  \
              sudo udevadm control --reload-rules && sudo udevadm trigger"
        ),
        io::ErrorKind::NotFound => format!("{e}\n设备或文件不存在"),
        _ => match e.raw_os_error() {
            Some(32) => format!("{e}\n设备拒绝了这条命令（可能不是同一套协议）"),
            Some(19) => format!("{e}\n设备已断开"),
            _ => e.to_string(),
        },
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn sleep_text(minutes: u8) -> String {
    if minutes == 0 {
        "关闭".into()
    } else {
        format!("{minutes} 分钟")
    }
}

pub fn state_dir() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state")
        })
        .join("mchose")
}

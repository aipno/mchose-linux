//! Device selection shared by the CLI and the RPC server.

use crate::cli::Options;
use crate::headset::{self, Headset};
use crate::hidraw;
use crate::keyboard::{self, Keyboard};
use crate::mouse::{self, Mouse};
use crate::util::{R, io_error};
use serde_json::Value;
use std::path::Path;

pub enum AnyDevice {
    Mouse(Mouse),
    Keyboard(Keyboard),
    Headset(Headset),
}

impl AnyDevice {
    pub fn run(&self, command: &str, args: &[String], opts: &Options) -> R {
        match self {
            AnyDevice::Mouse(dev) => mouse::run(dev, command, args, opts),
            AnyDevice::Keyboard(kb) => keyboard::run(kb, command, args, opts),
            AnyDevice::Headset(hs) => headset::run(hs, command, args, opts),
        }
    }

    pub fn rpc(&mut self, method: &str, request: &Value) -> R<(String, Option<Value>)> {
        match self {
            AnyDevice::Mouse(dev) => mouse::rpc(dev, method, request),
            AnyDevice::Keyboard(kb) => keyboard::rpc(kb, method, request),
            AnyDevice::Headset(hs) => headset::rpc(hs, method, request),
        }
    }
}

pub fn open(
    explicit: Option<&str>,
    force_keyboard: bool,
    force_mouse: bool,
    force_headset: bool,
) -> R<AnyDevice> {
    if let Some(path) = explicit {
        let node = hidraw::nodes()
            .map_err(io_error)?
            .into_iter()
            .find(|n| n.dev == Path::new(path));
        if force_keyboard {
            return keyboard::open(explicit).map(AnyDevice::Keyboard);
        }
        if force_headset {
            return headset::open(explicit).map(AnyDevice::Headset);
        }
        if force_mouse {
            return mouse::open(explicit).map(AnyDevice::Mouse);
        }
        if node.as_ref().is_some_and(keyboard::is_node) {
            return keyboard::open(explicit).map(AnyDevice::Keyboard);
        }
        if node.as_ref().is_some_and(headset::is_node) {
            return headset::open(explicit).map(AnyDevice::Headset);
        }
        return mouse::open(explicit).map(AnyDevice::Mouse);
    }

    let mut failures = Vec::new();
    if !force_keyboard && !force_headset {
        match mouse::open(None) {
            Ok(dev) => return Ok(AnyDevice::Mouse(dev)),
            Err(e) => failures.push(e),
        }
    }
    if !force_mouse && !force_headset {
        match keyboard::open(None) {
            Ok(dev) => return Ok(AnyDevice::Keyboard(dev)),
            Err(e) => failures.push(e),
        }
    }
    if !force_mouse && !force_keyboard {
        match headset::open(None) {
            Ok(dev) => return Ok(AnyDevice::Headset(dev)),
            Err(e) => failures.push(e),
        }
    }

    if force_keyboard {
        return Err(format!("没有找到键盘:\n  {}", failures.join("\n  ")));
    }
    if force_mouse {
        return Err(format!("没有找到鼠标:\n  {}", failures.join("\n  ")));
    }
    if force_headset {
        return Err(format!("没有找到耳机:\n  {}", failures.join("\n  ")));
    }
    Err(format!(
        "没有找到可用的迈从设备:\n  {}",
        failures.join("\n  ")
    ))
}

fn device_json(kind: &str, label: &str, node: &hidraw::Node) -> Value {
    serde_json::json!({
        "kind": kind,
        "kind_label": label,
        "path": node.dev.display().to_string(),
        "vid": format!("0x{:04x}", node.vid),
        "pid": format!("0x{:04x}", node.pid),
        "name": node.name,
        "label": format!("{label} · {}", node.name),
    })
}

pub fn devices(as_json: bool) -> R {
    let mice = mouse::nodes().map_err(io_error)?;
    let keyboards = keyboard::nodes().map_err(io_error)?;
    let headsets = headset::nodes().map_err(io_error)?;
    if mice.is_empty() && keyboards.is_empty() && headsets.is_empty() {
        if as_json {
            println!("[]");
        } else {
            println!("没有找到迈从鼠标、已支持的键盘或耳机。");
        }
        return Ok(());
    }
    if as_json {
        let list: Vec<Value> = mice
            .iter()
            .map(|n| device_json("mouse", "鼠标", n))
            .chain(keyboards.iter().map(|n| device_json("keyboard", "键盘", n)))
            .chain(headsets.iter().map(|n| device_json("headset", "耳机", n)))
            .collect();
        println!(
            "{}",
            serde_json::to_string(&list).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    for n in mice {
        println!(
            "鼠标    {}  {:04x}:{:04x}  {}",
            n.dev.display(),
            n.vid,
            n.pid,
            n.name
        );
    }
    for n in keyboards {
        println!(
            "键盘    {}  {:04x}:{:04x}  {}",
            n.dev.display(),
            n.vid,
            n.pid,
            n.name
        );
    }
    for n in headsets {
        println!(
            "耳机    {}  {:04x}:{:04x}  {}",
            n.dev.display(),
            n.vid,
            n.pid,
            n.name
        );
    }
    println!(
        "\n用 `mchose info` 读取第一个能响应的设备；同时连接时用 --keyboard / --mouse / --headset 选择。"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn device_json_has_the_fields_the_gui_uses() {
        let node = hidraw::Node {
            dev: PathBuf::from("/dev/hidraw0"),
            vid: 0x291d,
            pid: 0x385d,
            name: "C-Media Electronics Inc MCHOSE V9 PRO".into(),
            descriptor: Vec::new(),
        };
        let value = device_json("headset", "耳机", &node);
        assert_eq!(value["kind"].as_str(), Some("headset"));
        assert_eq!(value["path"].as_str(), Some("/dev/hidraw0"));
        assert_eq!(value["vid"].as_str(), Some("0x291d"));
        assert_eq!(value["pid"].as_str(), Some("0x385d"));
        assert_eq!(
            value["label"].as_str(),
            Some("耳机 · C-Media Electronics Inc MCHOSE V9 PRO")
        );
    }
}

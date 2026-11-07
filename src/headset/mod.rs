//! MCHOSE BLK headset: discovery, CLI commands, JSON state and RPC methods.

use crate::cli::Options;
use crate::hidraw::{self, HidRaw, Node};
use crate::util::{R, hex, io_error};
use serde_json::{Value, json};
use std::io;
use std::path::Path;
use std::time::Duration;

mod protocol;

pub struct Headset {
    h: HidRaw,
    node: Node,
    name: String,
    firmware: String,
    receiver_firmware: String,
}

pub fn is_node(node: &Node) -> bool {
    protocol::is_headset_node(node)
}

pub fn nodes() -> io::Result<Vec<Node>> {
    Ok(hidraw::nodes()?.into_iter().filter(is_node).collect())
}

fn from_node(node: Node) -> R<Headset> {
    let h = HidRaw::open(&node.dev).map_err(io_error)?;
    // A node that cannot answer the battery command is not our headset.
    protocol::read_battery(&h).map_err(io_error)?;
    // Firmware is informational; a headset that only answers battery still works.
    let firmware = protocol::read_firmware(&h, protocol::FIRMWARE_DEVICE).unwrap_or_default();
    let receiver_firmware =
        protocol::read_firmware(&h, protocol::FIRMWARE_RECEIVER).unwrap_or_default();
    Ok(Headset {
        h,
        name: protocol::device_name(&node.name),
        node,
        firmware,
        receiver_firmware,
    })
}

pub fn open(explicit: Option<&str>) -> R<Headset> {
    if let Some(path) = explicit {
        let node = hidraw::nodes()
            .map_err(io_error)?
            .into_iter()
            .find(|n| n.dev == Path::new(path))
            .ok_or_else(|| format!("{path} 不是可识别的 hidraw 节点"))?;
        if !is_node(&node) {
            return Err(format!(
                "{} 不是已支持的迈从耳机（当前支持 V9 PRO 等 BLK 系列 2.4G 耳机）",
                node.name
            ));
        }
        return from_node(node);
    }

    let nodes = nodes().map_err(io_error)?;
    if nodes.is_empty() {
        return Err(
            "没有找到已支持的迈从耳机。当前支持 V9 PRO 等 BLK 系列 2.4G 耳机（291d:385d）。".into(),
        );
    }
    let mut failures = Vec::new();
    for node in nodes {
        match from_node(node) {
            Ok(dev) => return Ok(dev),
            Err(e) => failures.push(e),
        }
    }
    Err(format!("没有可用的迈从耳机:\n  {}", failures.join("\n  ")))
}

fn firmware_text(dev: &Headset) -> String {
    protocol::firmware_text(&dev.firmware, &dev.receiver_firmware)
}

fn info(dev: &Headset) -> R {
    let battery = protocol::read_battery(&dev.h).map_err(io_error)?;
    let mode = protocol::read_audio_mode(&dev.h).map_err(io_error)?;
    println!("{}（耳机）", dev.name);
    println!(
        "  接口      {:04x}:{:04x}  {}",
        dev.node.vid,
        dev.node.pid,
        dev.node.dev.display()
    );
    println!("  固件      {}", firmware_text(dev));
    println!("  连接      2.4 GHz");
    println!(
        "  电量      {}%{}",
        battery.percent,
        suffix(battery.status_text())
    );
    println!("  音效      {}", protocol::mode_label(mode));
    Ok(())
}

fn suffix(text: &str) -> String {
    if text.is_empty() {
        String::new()
    } else {
        format!("（{text}）")
    }
}

fn show(dev: &Headset) -> R {
    let battery = protocol::read_battery(&dev.h).map_err(io_error)?;
    let mode = protocol::read_audio_mode(&dev.h).map_err(io_error)?;
    println!("音效模式  {}", protocol::mode_label(mode));
    println!(
        "电量      {}%{}",
        battery.percent,
        suffix(battery.status_text())
    );
    println!("固件      {}", firmware_text(dev));
    Ok(())
}

fn state_value(dev: &Headset) -> R<Value> {
    let battery = protocol::read_battery(&dev.h).map_err(io_error)?;
    let mode = protocol::read_audio_mode(&dev.h).map_err(io_error)?;
    Ok(state_from(dev, battery, mode))
}

fn state_from(dev: &Headset, battery: protocol::Battery, mode: u8) -> Value {
    json!({
        "kind": "headset",
        "name": dev.name,
        "firmware": firmware_text(dev),
        "headset_firmware": dev.firmware,
        "receiver_firmware": dev.receiver_firmware,
        "connection": "2.4 GHz",
        "connected": !battery.asleep(),
        "battery": battery.percent,
        "charging": battery.charging(),
        "charge_status": battery.status_text(),
        "sleep": battery.asleep(),
        "interface_vid": format!("0x{:04x}", dev.node.vid),
        "interface_pid": format!("0x{:04x}", dev.node.pid),
        "device": dev.node.dev.display().to_string(),
        "audio_mode": protocol::mode_id(mode),
        "audio_mode_index": mode,
        "audio_modes": protocol::AUDIO_MODES.iter()
            .map(|(id, name, value)| json!({"id": id, "name": name, "value": value}))
            .collect::<Vec<_>>(),
    })
}

fn status(dev: &Headset, as_json: bool) -> R {
    let value = state_value(dev)?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string(&value).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    println!(
        "{}  {}  {}%{}  音效 {}",
        value["name"].as_str().unwrap_or(""),
        value["connection"].as_str().unwrap_or(""),
        value["battery"].as_u64().unwrap_or(0),
        suffix(value["charge_status"].as_str().unwrap_or("")),
        value["audio_modes"]
            .as_array()
            .and_then(|modes| {
                let id = value["audio_mode"].as_str()?;
                modes.iter().find(|m| m["id"].as_str() == Some(id))
            })
            .and_then(|m| m["name"].as_str())
            .unwrap_or("未知"),
    );
    Ok(())
}

fn battery(dev: &Headset) -> R {
    let battery = protocol::read_battery(&dev.h).map_err(io_error)?;
    println!("{}%{}", battery.percent, suffix(battery.status_text()));
    Ok(())
}

fn mode(dev: &Headset, args: &[String]) -> R {
    match args.get(1) {
        Some(value) => {
            let mode = protocol::audio_mode(value).ok_or_else(|| {
                format!("未知音效模式: {value}（可用: game1 / game2 / music，或 0 / 1 / 2）")
            })?;
            protocol::set_audio_mode(&dev.h, mode).map_err(io_error)?;
            println!("音效模式 = {}", protocol::mode_label(mode));
        }
        None => {
            let mode = protocol::read_audio_mode(&dev.h).map_err(io_error)?;
            println!("音效模式 = {}", protocol::mode_label(mode));
        }
    }
    Ok(())
}

fn raw(dev: &Headset, args: &[String]) -> R {
    let report = args.get(1).ok_or("用法: mchose raw <55|aa> <hex...>")?;
    let data: Vec<u8> = args[2..]
        .iter()
        .map(|s| {
            u8::from_str_radix(s.trim_start_matches("0x"), 16)
                .map_err(|_| format!("不是十六进制字节: {s}"))
        })
        .collect::<Result<_, _>>()?;
    if data.is_empty() {
        return Err("至少要给一个命令字节".into());
    }
    if data.len() > protocol::REPORT_LEN {
        return Err(format!("负载最多 {} 字节", protocol::REPORT_LEN));
    }

    match report
        .trim_start_matches("0x")
        .to_ascii_lowercase()
        .as_str()
    {
        "55" => {
            let mut buf = [0u8; protocol::REPORT_LEN + 1];
            buf[0] = protocol::REPORT_ID;
            buf[1..1 + data.len()].copy_from_slice(&data);
            dev.h.write_report(&buf).map_err(io_error)?;
            let mut reply = [0u8; protocol::REPORT_LEN + 1];
            let n = dev
                .h
                .read_report(&mut reply, Duration::from_millis(1000))
                .map_err(io_error)?;
            println!("发送  55 {}", hex(&data));
            println!("回复  {}", hex(&reply[..n]));
        }
        "aa" => {
            let mut buf = [0u8; protocol::REPORT_LEN + 1];
            buf[0] = protocol::FIRMWARE_REPORT_ID;
            buf[1..1 + data.len()].copy_from_slice(&data);
            dev.h.set_feature(&buf).map_err(io_error)?;
            std::thread::sleep(Duration::from_millis(300));
            let mut reply = [0u8; protocol::REPORT_LEN + 1];
            reply[0] = protocol::FIRMWARE_REPORT_ID;
            let n = dev.h.get_feature(&mut reply).map_err(io_error)?;
            println!("发送  aa {}", hex(&data));
            println!("回复  {}", hex(&reply[..n]));
        }
        other => {
            return Err(format!(
                "耳机 raw 只支持 55（输出）或 aa（feature）: {other}"
            ));
        }
    }
    Ok(())
}

pub fn rpc(dev: &mut Headset, method: &str, request: &Value) -> R<(String, Option<Value>)> {
    match method {
        "status" | "refresh" => Ok(("已刷新".into(), Some(state_value(dev)?))),
        "setAudioMode" => {
            let value = request
                .get("mode")
                .and_then(Value::as_str)
                .ok_or("缺少参数或类型不对: mode")?;
            let mode =
                protocol::audio_mode(value).ok_or_else(|| format!("未知音效模式: {value}"))?;
            protocol::set_audio_mode(&dev.h, mode).map_err(io_error)?;
            Ok((
                format!("音效模式 = {}", protocol::mode_label(mode)),
                Some(state_value(dev)?),
            ))
        }
        other => Err(format!("耳机不支持方法: {other}")),
    }
}

pub fn run(dev: &Headset, command: &str, args: &[String], opts: &Options) -> R {
    match command {
        "info" => info(dev),
        "show" => show(dev),
        "status" => status(dev, opts.json),
        "battery" => battery(dev),
        "mode" => mode(dev, args),
        "raw" => raw(dev, args),
        "backup" | "restore" => Err("耳机没有可备份的配置块".into()),
        "dpi" | "stage" | "rate" | "debounce" | "sleep" | "lod" | "profile" => {
            Err("这是鼠标命令，但当前连接的是耳机；用 --mouse 选择鼠标".into())
        }
        "light" | "performance" | "keys" | "key" | "rgb" => {
            Err("这是键盘命令，但当前连接的是耳机；用 --keyboard 选择键盘".into())
        }
        other => Err(format!("未知命令: {other}\n运行 `mchose help` 查看用法")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn sample() -> (Headset, protocol::Battery) {
        let h = HidRaw::open(Path::new("/dev/null")).unwrap();
        let node = Node {
            dev: PathBuf::from("/dev/hidraw0"),
            vid: 0x291d,
            pid: 0x385d,
            name: "C-Media Electronics Inc MCHOSE V9 PRO".into(),
            descriptor: Vec::new(),
        };
        (
            Headset {
                h,
                node,
                name: "V9 PRO".into(),
                firmware: "0036".into(),
                receiver_firmware: "0012".into(),
            },
            protocol::Battery {
                percent: 85,
                status: 3,
            },
        )
    }

    #[test]
    fn headset_state_has_the_fields_the_gui_expects() {
        let (dev, battery) = sample();
        let value = state_from(&dev, battery, 2);
        assert_eq!(value["kind"].as_str(), Some("headset"));
        assert_eq!(value["name"].as_str(), Some("V9 PRO"));
        assert_eq!(value["battery"].as_u64(), Some(85));
        assert_eq!(value["charging"].as_bool(), Some(true));
        assert_eq!(value["firmware"].as_str(), Some("耳机 0036 · 接收器 0012"));
        assert_eq!(value["audio_mode"].as_str(), Some("music"));
        assert_eq!(value["audio_modes"].as_array().unwrap().len(), 3);
    }
}

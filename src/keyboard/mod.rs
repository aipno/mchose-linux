//! MCHOSE K99 V2 keyboard: discovery, CLI commands, JSON state and RPC methods.

use crate::cli::{Options, num, take_flag, take_option};
use crate::hidraw::{self, HidRaw, Node};
use crate::util::{R, hex, io_error, sleep_text, state_dir};
use serde_json::{Value, json};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

mod protocol;

pub struct Keyboard {
    h: HidRaw,
    node: Node,
}

pub fn open(explicit: Option<&str>) -> R<Keyboard> {
    if let Some(path) = explicit {
        let node = hidraw::nodes()
            .map_err(io_error)?
            .into_iter()
            .find(|n| n.dev == Path::new(path))
            .ok_or_else(|| format!("{path} 不是可识别的 hidraw 节点"))?;
        if !protocol::is_keyboard_node(&node) {
            return Err(format!(
                "{} 不是已支持的键盘配置接口（当前只支持 K99 V2 有线）",
                node.name
            ));
        }
        let h = HidRaw::open(Path::new(path)).map_err(io_error)?;
        protocol::read_battery(&h).map_err(io_error)?;
        return Ok(Keyboard { h, node });
    }

    let nodes = nodes().map_err(io_error)?;
    if nodes.is_empty() {
        return Err(
            "没有找到已支持的迈从键盘。当前支持 K99 V2 有线（258a:010c）；请确认键盘处于有线模式。"
                .into(),
        );
    }
    let mut failures = Vec::new();
    for node in nodes {
        match HidRaw::open(&node.dev) {
            Ok(h) => match protocol::read_battery(&h) {
                Ok(_) => return Ok(Keyboard { h, node }),
                Err(e) => failures.push(format!("{}: {}", node.dev.display(), io_error(e))),
            },
            Err(e) => failures.push(format!("{}: {}", node.dev.display(), io_error(e))),
        }
    }
    Err(format!("没有可用的迈从键盘:\n  {}", failures.join("\n  ")))
}

pub fn is_node(node: &Node) -> bool {
    protocol::is_keyboard_node(node)
}

pub fn nodes() -> io::Result<Vec<Node>> {
    Ok(hidraw::nodes()?.into_iter().filter(is_node).collect())
}

fn kb_charging(status: u8) -> bool {
    status & 0x0F != 0
}

fn kb_info(kb: &Keyboard) -> R {
    let (battery, status) = protocol::read_battery(&kb.h).map_err(io_error)?;
    let perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
    let mode = perf.light_mode();
    println!("{}（键盘）", protocol::NAME);
    println!(
        "  接口      {:04x}:{:04x}  {}",
        kb.node.vid,
        kb.node.pid,
        kb.node.dev.display()
    );
    println!("  连接      USB 有线");
    println!(
        "  电量      {}%{}",
        battery,
        if kb_charging(status) {
            "（充电中）"
        } else {
            ""
        }
    );
    println!("  回报率    {} Hz", perf.rate_hz());
    println!("  休眠      {}", sleep_text(perf.sleep_minutes()));
    println!("  灯效      {}", protocol::light_name(mode));
    if protocol::Performance::light_slot(mode).is_some() {
        println!("  亮度      {}%", perf.brightness(mode));
        println!("  速度      {}", perf.speed(mode) + 1);
    }
    println!(
        "  延迟      {}",
        if perf.latency_speed() {
            "速度模式"
        } else {
            "标准模式"
        }
    );
    println!(
        "  Win 锁    {}",
        if perf.win_key_locked() { "开" } else { "关" }
    );
    println!("  Mac 模式  {}", if perf.mac_mode() { "开" } else { "关" });
    Ok(())
}

fn kb_show(kb: &Keyboard) -> R {
    let perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
    let light = protocol::Light::read(&kb.h).map_err(io_error)?;
    let mode = perf.light_mode();
    println!("灯效      {}（{}）", protocol::light_name(mode), mode);
    if protocol::Performance::light_slot(mode).is_some() {
        println!("亮度      {}%", perf.brightness(mode));
        println!("速度      {}", perf.speed(mode) + 1);
        println!(
            "多彩      {}",
            if perf.multi_color(mode) == 7 {
                "开"
            } else {
                "关"
            }
        );
        match light.color(mode) {
            Some([r, g, b]) => println!("颜色      #{r:02x}{g:02x}{b:02x}"),
            None => println!("颜色      -"),
        }
    }
    println!("回报率    {} Hz", perf.rate_hz());
    println!("休眠      {}", sleep_text(perf.sleep_minutes()));
    println!(
        "延迟      {}",
        if perf.latency_speed() {
            "速度模式"
        } else {
            "标准模式"
        }
    );
    println!(
        "Win 锁    {}",
        if perf.win_key_locked() { "开" } else { "关" }
    );
    println!("Mac 模式  {}", if perf.mac_mode() { "开" } else { "关" });
    println!(
        "按键      {} 键；用 `mchose keys [Default|Fn|Fn2]` 查看",
        protocol::KEY_COUNT
    );
    Ok(())
}

fn kb_battery(kb: &Keyboard) -> R {
    let (battery, status) = protocol::read_battery(&kb.h).map_err(io_error)?;
    if kb_charging(status) {
        println!("{battery}% 充电中");
    } else {
        println!("{battery}%");
    }
    Ok(())
}

fn kb_state_value(kb: &Keyboard) -> R<Value> {
    let (battery, status) = protocol::read_battery(&kb.h).map_err(io_error)?;
    let perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
    let light = protocol::Light::read(&kb.h).map_err(io_error)?;
    Ok(kb_state_from(kb, battery, status, &perf, &light))
}

fn kb_state_from(
    kb: &Keyboard,
    battery: u8,
    status: u8,
    perf: &protocol::Performance,
    light: &protocol::Light,
) -> Value {
    let mode = perf.light_mode();
    let color = light
        .color(mode)
        .map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
        .unwrap_or_default();
    json!({
        "kind": "keyboard",
        "name": protocol::NAME,
        "firmware": "",
        "connection": "USB 有线",
        "connected": true,
        "battery": battery,
        "charging": kb_charging(status),
        "interface_vid": format!("0x{:04x}", kb.node.vid),
        "interface_pid": format!("0x{:04x}", kb.node.pid),
        "device": kb.node.dev.display().to_string(),
        "light_mode": mode,
        "light_modes": protocol::LIGHT_MODES.iter().map(|(id, name, brightness, speed, color)| {
            json!({
                "id": id,
                "name": name,
                "brightness_disabled": brightness,
                "speed_disabled": speed,
                "color_disabled": color,
            })
        }).collect::<Vec<_>>(),
        "brightness": perf.brightness(mode),
        "light_speed": perf.speed(mode),
        "light_multi": perf.multi_color(mode) == 7,
        "light_color": color,
        "rate_hz": perf.rate_hz(),
        "rates": protocol::RATES,
        "sleep_minutes": perf.sleep_minutes(),
        "sleep_options": protocol::SLEEP_OPTIONS,
        "latency": if perf.latency_speed() { "speed" } else { "standard" },
        "win_key_locked": perf.win_key_locked(),
        "mac_mode": perf.mac_mode(),
        "key_count": protocol::KEY_COUNT,
        "key_names": protocol::KEY_NAMES.to_vec(),
        "key_layers": protocol::LAYER_NAMES.to_vec(),
    })
}

/// Functions the GUI can map a key to. The first entry resets the key.
fn key_targets_value() -> Value {
    let mut targets = Vec::with_capacity(protocol::FUNCTIONS.len() + 1);
    targets.push(json!({"name": "默认", "value": hex(&[0u8; 4])}));
    for (name, code) in protocol::FUNCTIONS {
        targets.push(json!({"name": name, "value": hex(code)}));
    }
    Value::Array(targets)
}

fn request_key_layer(request: &Value) -> R<u8> {
    let layer = match request.get("layer") {
        None => 0,
        Some(value) => value
            .as_u64()
            .ok_or("按键层需要 0-2 的数字")?
            .try_into()
            .map_err(|_| "按键层超出范围")?,
    };
    if layer > 2 {
        return Err("按键层需要 Default / Fn / Fn2（0-2）".into());
    }
    Ok(layer)
}

/// Keyboard state plus one key layer and the target catalog. This is what the
/// GUI needs to render the key-remap panel; it costs one extra 452-byte read.
fn kb_state_with_keys(kb: &Keyboard, layer: u8) -> R<Value> {
    let data = protocol::KeyLayer::read(&kb.h, layer).map_err(io_error)?;
    let mut value = kb_state_value(kb)?;
    let keys = (0..protocol::KEY_COUNT)
        .filter_map(|i| {
            let code = data.get(i)?;
            Some(json!({
                "index": i,
                "key": protocol::KEY_NAMES[i],
                "value": hex(&code),
                "name": protocol::function_name(code).unwrap_or(""),
            }))
        })
        .collect::<Vec<_>>();
    if let Some(map) = value.as_object_mut() {
        map.insert("key_layer".into(), json!(layer));
        map.insert(
            "key_layer_name".into(),
            json!(protocol::LAYER_NAMES[layer as usize]),
        );
        map.insert("key_map".into(), Value::Array(keys));
        map.insert("key_targets".into(), key_targets_value());
    }
    Ok(value)
}

fn kb_status(kb: &Keyboard, as_json: bool) -> R {
    let value = kb_state_value(kb)?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string(&value).map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    println!(
        "{}  {}  {}%{}",
        protocol::NAME,
        value["connection"].as_str().unwrap_or(""),
        value["battery"].as_u64().unwrap_or(0),
        if value["charging"].as_bool().unwrap_or(false) {
            " 充电中"
        } else {
            ""
        }
    );
    println!(
        "灯效 {} 亮度 {}% 速度 {} 回报率 {} Hz 休眠 {} 延迟 {} Win锁 {} Mac {}",
        value["light_modes"]
            .as_array()
            .and_then(|a| {
                let id = value["light_mode"].as_u64()?;
                a.iter().find(|m| m["id"].as_u64() == Some(id))
            })
            .and_then(|m| m["name"].as_str())
            .unwrap_or("未知"),
        value["brightness"].as_u64().unwrap_or(0),
        value["light_speed"].as_u64().unwrap_or(0) + 1,
        value["rate_hz"].as_u64().unwrap_or(0),
        sleep_text(value["sleep_minutes"].as_u64().unwrap_or(0) as u8),
        if value["latency"].as_str() == Some("speed") {
            "速度"
        } else {
            "标准"
        },
        if value["win_key_locked"].as_bool().unwrap_or(false) {
            "开"
        } else {
            "关"
        },
        if value["mac_mode"].as_bool().unwrap_or(false) {
            "开"
        } else {
            "关"
        },
    );
    Ok(())
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" | "开" => Some(true),
        "0" | "off" | "false" | "no" | "关" => Some(false),
        _ => None,
    }
}

fn kb_light(kb: &Keyboard, args: &[String]) -> R {
    let mut args = args.to_vec();
    let mode_opt = take_option(&mut args, "--mode");
    let brightness_opt = take_option(&mut args, "--brightness");
    let speed_opt = take_option(&mut args, "--speed");
    let color_opt = take_option(&mut args, "--color");
    let multi_opt = take_option(&mut args, "--multi");
    if mode_opt.is_none()
        && brightness_opt.is_none()
        && speed_opt.is_none()
        && color_opt.is_none()
        && multi_opt.is_none()
    {
        return kb_show(kb);
    }

    let mut perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
    let mut changed = false;
    if let Some(value) = mode_opt {
        let mode = protocol::light_mode(&value)
            .ok_or_else(|| format!("未知灯效: {value}（用 `mchose show` 查看可用编号）"))?;
        perf.set_light_mode(mode);
        perf.set_light_type(u8::from(mode == protocol::CUSTOM_LIGHT_MODE));
        changed = true;
    }
    let mode = perf.light_mode();
    if let Some(value) = brightness_opt {
        let brightness: u8 = value
            .parse()
            .map_err(|_| format!("亮度格式不对: {value}"))?;
        if brightness > 100 {
            return Err("亮度范围是 0-100".into());
        }
        perf.set_brightness(mode, brightness)?;
        changed = true;
    }
    if let Some(value) = speed_opt {
        let speed: u8 = value
            .parse()
            .map_err(|_| format!("速度格式不对: {value}"))?;
        perf.set_speed(mode, speed)?;
        changed = true;
    }
    if let Some(value) = multi_opt {
        let on = parse_bool(&value).ok_or_else(|| format!("--multi 需要 on/off: {value}"))?;
        perf.set_multi_color(mode, if on { 7 } else { 0 })?;
        changed = true;
    }
    let rgb = match color_opt {
        Some(value) => {
            if mode == protocol::CUSTOM_LIGHT_MODE {
                return Err("自定义灯效请用 `mchose rgb <RRGGBB> --all` 或 `--key <按键>`".into());
            }
            Some(
                protocol::parse_color(&value)
                    .ok_or_else(|| format!("颜色格式不对（需要 RRGGBB）: {value}"))?,
            )
        }
        None => None,
    };

    if changed {
        auto_backup_keyboard(kb)?;
        perf.write(&kb.h).map_err(io_error)?;
    }
    if let Some(rgb) = rgb {
        auto_backup_keyboard(kb)?;
        let mut light = protocol::Light::read(&kb.h).map_err(io_error)?;
        light.set_color(mode, rgb)?;
        light.write(&kb.h).map_err(io_error)?;
    }
    kb_show(kb)
}

fn kb_performance(kb: &Keyboard, args: &[String]) -> R {
    let mut args = args.to_vec();
    let rate_opt = take_option(&mut args, "--rate");
    let sleep_opt = take_option(&mut args, "--sleep");
    let latency_opt = take_option(&mut args, "--latency");
    let win_opt = take_option(&mut args, "--winlock");
    let mac_opt = take_option(&mut args, "--mac");
    if rate_opt.is_none()
        && sleep_opt.is_none()
        && latency_opt.is_none()
        && win_opt.is_none()
        && mac_opt.is_none()
    {
        return kb_show(kb);
    }

    let mut perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
    if let Some(value) = rate_opt {
        let hz: u32 = value
            .parse()
            .map_err(|_| format!("回报率格式不对: {value}"))?;
        perf.set_rate_hz(hz)?;
    }
    if let Some(value) = sleep_opt {
        let minutes: u8 = value
            .parse()
            .map_err(|_| format!("休眠格式不对: {value}"))?;
        perf.set_sleep_minutes(minutes)?;
    }
    if let Some(value) = latency_opt {
        match value.to_ascii_lowercase().as_str() {
            "speed" | "fast" | "速度" => perf.set_latency_speed(true),
            "standard" | "std" | "标准" => perf.set_latency_speed(false),
            _ => return Err(format!("--latency 需要 standard 或 speed: {value}")),
        }
    }
    if let Some(value) = win_opt {
        let on = parse_bool(&value).ok_or_else(|| format!("--winlock 需要 on/off: {value}"))?;
        perf.set_win_key_locked(on);
    }
    if let Some(value) = mac_opt {
        let on = parse_bool(&value).ok_or_else(|| format!("--mac 需要 on/off: {value}"))?;
        perf.set_mac_mode(on);
    }
    auto_backup_keyboard(kb)?;
    perf.write(&kb.h).map_err(io_error)?;
    kb_show(kb)
}

fn kb_rate(kb: &Keyboard, args: &[String]) -> R {
    let hz: u32 = num(args.get(1), "rate <250|500|1000>")?;
    let mut perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
    perf.set_rate_hz(hz)?;
    auto_backup_keyboard(kb)?;
    perf.write(&kb.h).map_err(io_error)?;
    println!("回报率 = {} Hz", perf.rate_hz());
    Ok(())
}

fn kb_sleep(kb: &Keyboard, args: &[String]) -> R {
    let minutes: u8 = num(args.get(1), "sleep <分钟>")?;
    let mut perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
    perf.set_sleep_minutes(minutes)?;
    auto_backup_keyboard(kb)?;
    perf.write(&kb.h).map_err(io_error)?;
    println!("休眠 = {}", sleep_text(perf.sleep_minutes()));
    Ok(())
}

fn kb_keys(kb: &Keyboard, args: &[String], as_json: bool) -> R {
    let mut args = args.to_vec();
    let layer_opt = take_option(&mut args, "--layer");
    let layer_name = layer_opt
        .as_deref()
        .or_else(|| args.get(1).map(String::as_str))
        .unwrap_or("Default");
    let layer = protocol::layer_code(layer_name)
        .ok_or_else(|| format!("按键层需要 Default / Fn / Fn2: {layer_name}"))?;
    let data = protocol::KeyLayer::read(&kb.h, layer).map_err(io_error)?;
    if as_json {
        let keys = (0..protocol::KEY_COUNT)
            .filter_map(|i| {
                let code = data.get(i)?;
                Some(json!({
                    "index": i,
                    "key": protocol::KEY_NAMES[i],
                    "value": hex(&code),
                    "name": protocol::function_name(code).unwrap_or(""),
                }))
            })
            .collect::<Vec<_>>();
        println!(
            "{}",
            serde_json::to_string(&json!({
                "layer": protocol::LAYER_NAMES[layer as usize],
                "layer_index": layer,
                "keys": keys,
            }))
            .map_err(|e| e.to_string())?
        );
        return Ok(());
    }
    println!(
        "按键层 {}（{} 键）",
        protocol::LAYER_NAMES[layer as usize],
        protocol::KEY_COUNT
    );
    for i in 0..protocol::KEY_COUNT {
        let Some(code) = data.get(i) else { continue };
        let name = protocol::function_name(code).unwrap_or("-");
        println!(
            "{i:3}  {:<15} {}  {name}",
            protocol::KEY_NAMES[i],
            hex(&code)
        );
    }
    Ok(())
}

fn kb_key(kb: &Keyboard, args: &[String]) -> R {
    let layer_name = args.get(1).ok_or("用法: mchose key <层> <按键> <目标>")?;
    let key_name = args.get(2).ok_or("用法: mchose key <层> <按键> <目标>")?;
    let target = args.get(3).ok_or("用法: mchose key <层> <按键> <目标>")?;
    let layer = protocol::layer_code(layer_name)
        .ok_or_else(|| format!("按键层需要 Default / Fn / Fn2: {layer_name}"))?;
    let index = protocol::key_index(key_name)
        .ok_or_else(|| format!("未知按键: {key_name}（用 `mchose keys` 查看）"))?;
    let code = protocol::function_code(target)
        .or_else(|| protocol::parse_hex(target))
        .ok_or_else(|| format!("未知目标按键或十六进制编码: {target}"))?;
    let mut data = protocol::KeyLayer::read(&kb.h, layer).map_err(io_error)?;
    let old = data.get(index).unwrap_or([0; 4]);
    data.set(index, code)?;
    auto_backup_keyboard(kb)?;
    data.write(&kb.h).map_err(io_error)?;
    println!(
        "{} / {}: {} -> {}",
        protocol::LAYER_NAMES[layer as usize],
        protocol::KEY_NAMES[index],
        protocol::function_name(old).unwrap_or("?"),
        protocol::function_name(code).unwrap_or(&hex(&code))
    );
    Ok(())
}

fn kb_rgb(kb: &Keyboard, args: &[String]) -> R {
    let mut args = args.to_vec();
    let all = take_flag(&mut args, "--all");
    let key_opt = take_option(&mut args, "--key");
    let value = args
        .get(1)
        .ok_or("用法: mchose rgb <RRGGBB> [--all | --key <按键>]")?;
    let rgb = protocol::parse_color(value)
        .ok_or_else(|| format!("颜色格式不对（需要 RRGGBB）: {value}"))?;
    if all && key_opt.is_some() {
        return Err("--all 和 --key 只能选一个".into());
    }

    auto_backup_keyboard(kb)?;
    let mut perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
    if perf.light_mode() != protocol::CUSTOM_LIGHT_MODE || perf.light_type() != 1 {
        perf.set_light_mode(protocol::CUSTOM_LIGHT_MODE);
        perf.set_light_type(1);
        perf.write(&kb.h).map_err(io_error)?;
    }
    let mut diy = protocol::Diy::read(&kb.h).map_err(io_error)?;
    if let Some(name) = key_opt {
        let index = protocol::key_index(&name)
            .ok_or_else(|| format!("未知按键: {name}（用 `mchose keys` 查看）"))?;
        diy.set(index, rgb)?;
        println!(
            "{} = #{:02x}{:02x}{:02x}",
            protocol::KEY_NAMES[index],
            rgb[0],
            rgb[1],
            rgb[2]
        );
    } else {
        diy.fill(rgb);
        println!("全部灯珠 = #{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
    }
    diy.write(&kb.h).map_err(io_error)?;
    Ok(())
}

fn decode_hex(value: &str) -> R<Vec<u8>> {
    let clean = value.trim().replace([' ', '\n', '\r', '\t'], "");
    if !clean.is_ascii() || clean.len() % 2 != 0 {
        return Err("十六进制数据长度必须是偶数且只含 ASCII 十六进制字符".into());
    }
    let mut out = Vec::with_capacity(clean.len() / 2);
    for i in (0..clean.len()).step_by(2) {
        out.push(
            u8::from_str_radix(&clean[i..i + 2], 16)
                .map_err(|_| format!("不是十六进制数据: {}", &clean[i..i + 2]))?,
        );
    }
    Ok(out)
}

fn keyboard_backup_json(kb: &Keyboard) -> R<Value> {
    let (battery, status) = protocol::read_battery(&kb.h).map_err(io_error)?;
    let perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
    let light = protocol::Light::read(&kb.h).map_err(io_error)?;
    let diy = protocol::Diy::read(&kb.h).map_err(io_error)?;
    let mut keys = Vec::new();
    for layer in 0..3u8 {
        let data = protocol::KeyLayer::read(&kb.h, layer).map_err(io_error)?;
        keys.push(hex(data.raw()));
    }
    Ok(json!({
        "format": "mchose-keyboard-backup",
        "version": 1,
        "model": protocol::NAME,
        "battery": battery,
        "status": status,
        "performance": hex(perf.raw()),
        "light": hex(light.raw()),
        "diy": hex(diy.raw()),
        "keys": keys,
    }))
}

fn save_keyboard_backup(kb: &Keyboard, path: Option<&Path>) -> R<(PathBuf, usize)> {
    let value = keyboard_backup_json(kb)?;
    let text = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
    let path = path.map(Path::to_path_buf).unwrap_or_else(|| {
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        PathBuf::from(format!("mchose-keyboard-{epoch}.json"))
    });
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("无法创建 {}: {e}", dir.display()))?;
    }
    fs::write(&path, &text).map_err(|e| format!("无法写入 {}: {e}", path.display()))?;
    Ok((path, text.len()))
}

fn auto_backup_keyboard(kb: &Keyboard) -> R {
    let path = state_dir().join("keyboard.original.json");
    if path.exists() {
        return Ok(());
    }
    let (path, len) = save_keyboard_backup(kb, Some(&path))?;
    eprintln!("已保存键盘原始配置: {}（{len} 字节）", path.display());
    Ok(())
}

fn kb_backup(kb: &Keyboard, args: &[String]) -> R {
    let path = args.get(1).map(PathBuf::from);
    let (path, len) = save_keyboard_backup(kb, path.as_deref())?;
    println!("已保存 {len} 字节到 {}", path.display());
    Ok(())
}

fn kb_restore(kb: &Keyboard, args: &[String]) -> R {
    let path = args.get(1).ok_or("用法: mchose restore <文件>")?;
    let text = fs::read_to_string(path).map_err(|e| format!("无法读取 {path}: {e}"))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|e| format!("{path} 不是有效的键盘备份: {e}"))?;
    if value["format"].as_str() != Some("mchose-keyboard-backup") {
        return Err(format!("{path} 不是键盘备份文件"));
    }
    if value["model"].as_str() != Some(protocol::NAME) {
        return Err(format!(
            "备份型号是 {}，当前键盘是 {}",
            value["model"].as_str().unwrap_or("?"),
            protocol::NAME
        ));
    }

    let perf = protocol::Performance::from_raw(decode_hex(
        value["performance"]
            .as_str()
            .ok_or("备份缺少 performance")?,
    )?)
    .map_err(|e| e.to_string())?;
    let light = protocol::Light::from_raw(decode_hex(
        value["light"].as_str().ok_or("备份缺少 light")?,
    )?)
    .map_err(|e| e.to_string())?;
    let diy = protocol::Diy::from_raw(decode_hex(value["diy"].as_str().ok_or("备份缺少 diy")?)?)
        .map_err(|e| e.to_string())?;
    let keys = value["keys"].as_array().ok_or("备份缺少 keys")?;
    if keys.len() != 3 {
        return Err("备份需要 Default / Fn / Fn2 三层按键".into());
    }
    let mut layers = Vec::new();
    for (i, layer) in keys.iter().enumerate() {
        let raw = decode_hex(layer.as_str().ok_or("keys 里不是字符串")?)?;
        layers.push(protocol::KeyLayer::from_raw(i as u8, raw).map_err(|e| e.to_string())?);
    }

    auto_backup_keyboard(kb)?;
    let mut light = light;
    light.write(&kb.h).map_err(io_error)?;
    let mut diy = diy;
    diy.write(&kb.h).map_err(io_error)?;
    for layer in &mut layers {
        layer.write(&kb.h).map_err(io_error)?;
    }
    let mut perf = perf;
    perf.write(&kb.h).map_err(io_error)?;
    println!("已恢复键盘配置: {path}");
    Ok(())
}

fn kb_raw(kb: &Keyboard, args: &[String]) -> R {
    if args.len() < 2 {
        return Err("用法: mchose raw <hex...>（键盘一帧最多 519 字节）".into());
    }
    let body: Vec<u8> = args[1..]
        .iter()
        .map(|s| {
            u8::from_str_radix(s.trim_start_matches("0x"), 16)
                .map_err(|_| format!("不是十六进制字节: {s}"))
        })
        .collect::<Result<_, _>>()?;
    if body.len() > protocol::PAYLOAD_LEN {
        return Err(format!("键盘帧最多 {} 字节", protocol::PAYLOAD_LEN));
    }
    let reply = protocol::raw(&kb.h, &body).map_err(io_error)?;
    println!("发送  {}", hex(&body));
    if !reply.is_empty() {
        println!("回复  {}", hex(&reply));
    }
    Ok(())
}
pub fn rpc(kb: &Keyboard, method: &str, request: &Value) -> R<(String, Option<Value>)> {
    match method {
        "status" | "refresh" => Ok(("已刷新".into(), Some(kb_state_value(kb)?))),
        "setLight" => {
            let mut perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
            let mut changed = false;
            if let Some(mode) = request.get("mode").and_then(Value::as_u64) {
                let mode = u8::try_from(mode).map_err(|_| "灯效编号不对")?;
                if !protocol::LIGHT_MODES.iter().any(|(id, ..)| *id == mode) {
                    return Err(format!("未知灯效: {mode}"));
                }
                perf.set_light_mode(mode);
                perf.set_light_type(u8::from(mode == protocol::CUSTOM_LIGHT_MODE));
                changed = true;
            }
            let mode = perf.light_mode();
            let has_slot = protocol::Performance::light_slot(mode).is_some();
            if let Some(value) = request.get("brightness").and_then(Value::as_u64) {
                let value = u8::try_from(value).map_err(|_| "亮度超出范围")?;
                if value > 100 {
                    return Err("亮度范围是 0-100".into());
                }
                if has_slot {
                    perf.set_brightness(mode, value)?;
                    changed = true;
                }
            }
            if let Some(value) = request.get("speed").and_then(Value::as_u64) {
                let value = u8::try_from(value).map_err(|_| "速度超出范围")?;
                if has_slot {
                    perf.set_speed(mode, value)?;
                    changed = true;
                }
            }
            if let Some(on) = request.get("multi").and_then(Value::as_bool) {
                if has_slot {
                    perf.set_multi_color(mode, if on { 7 } else { 0 })?;
                    changed = true;
                }
            }
            let color = request
                .get("color")
                .and_then(Value::as_str)
                .and_then(protocol::parse_color);
            if changed {
                auto_backup_keyboard(kb)?;
                perf.write(&kb.h).map_err(io_error)?;
            }
            if let Some(rgb) = color {
                if protocol::Light::color_offset(mode).is_some() {
                    let mut light = protocol::Light::read(&kb.h).map_err(io_error)?;
                    light.set_color(mode, rgb)?;
                    light.write(&kb.h).map_err(io_error)?;
                }
            }
            Ok(("已更新灯光".into(), Some(kb_state_value(kb)?)))
        }
        "setPerformance" => {
            let mut perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
            if let Some(hz) = request.get("rate_hz").and_then(Value::as_u64) {
                perf.set_rate_hz(u32::try_from(hz).map_err(|_| "回报率超出范围")?)?;
            }
            if let Some(minutes) = request.get("sleep_minutes").and_then(Value::as_u64) {
                perf.set_sleep_minutes(u8::try_from(minutes).map_err(|_| "休眠时间超出范围")?)?;
            }
            if let Some(latency) = request.get("latency").and_then(Value::as_str) {
                match latency {
                    "speed" => perf.set_latency_speed(true),
                    "standard" => perf.set_latency_speed(false),
                    other => return Err(format!("未知延迟模式: {other}")),
                }
            }
            if let Some(on) = request.get("win_key_locked").and_then(Value::as_bool) {
                perf.set_win_key_locked(on);
            }
            if let Some(on) = request.get("mac_mode").and_then(Value::as_bool) {
                perf.set_mac_mode(on);
            }
            auto_backup_keyboard(kb)?;
            perf.write(&kb.h).map_err(io_error)?;
            Ok(("已更新性能设置".into(), Some(kb_state_value(kb)?)))
        }
        "keyMap" => {
            let layer = request_key_layer(request)?;
            Ok((
                format!("已读取按键层 {}", protocol::LAYER_NAMES[layer as usize]),
                Some(kb_state_with_keys(kb, layer)?),
            ))
        }
        "setKey" => {
            let layer = request_key_layer(request)?;
            let index = request
                .get("index")
                .and_then(Value::as_u64)
                .ok_or("缺少参数或类型不对: index")?;
            let index = usize::try_from(index).map_err(|_| "按键序号超出范围")?;
            if index >= protocol::KEY_COUNT {
                return Err(format!("按键序号需要在 0-{} 之间", protocol::KEY_COUNT - 1));
            }
            let target = request
                .get("target")
                .and_then(Value::as_str)
                .ok_or("缺少参数或类型不对: target")?;
            let code = protocol::function_code(target)
                .or_else(|| protocol::parse_hex(target))
                .ok_or_else(|| format!("未知目标按键或十六进制编码: {target}"))?;
            let mut data = protocol::KeyLayer::read(&kb.h, layer).map_err(io_error)?;
            let old = data.get(index).unwrap_or([0; 4]);
            data.set(index, code)?;
            auto_backup_keyboard(kb)?;
            data.write(&kb.h).map_err(io_error)?;
            let message = format!(
                "{} / {}: {} -> {}",
                protocol::LAYER_NAMES[layer as usize],
                protocol::KEY_NAMES[index],
                protocol::function_name(old).unwrap_or("?"),
                protocol::function_name(code).unwrap_or(&hex(&code))
            );
            Ok((message, Some(kb_state_with_keys(kb, layer)?)))
        }
        "setRgb" => {
            let color = request
                .get("color")
                .and_then(Value::as_str)
                .and_then(protocol::parse_color)
                .ok_or("颜色格式不对（需要 #RRGGBB）")?;
            let all = request.get("all").and_then(Value::as_bool).unwrap_or(false);
            let index = request
                .get("index")
                .and_then(Value::as_u64)
                .map(|value| usize::try_from(value).map_err(|_| "按键序号超出范围"))
                .transpose()?;
            if all && index.is_some() {
                return Err("all 和 index 只能选一个".into());
            }
            if index.is_some_and(|index| index >= protocol::KEY_COUNT) {
                return Err(format!("按键序号需要在 0-{} 之间", protocol::KEY_COUNT - 1));
            }

            auto_backup_keyboard(kb)?;
            let mut perf = protocol::Performance::read(&kb.h).map_err(io_error)?;
            if perf.light_mode() != protocol::CUSTOM_LIGHT_MODE || perf.light_type() != 1 {
                perf.set_light_mode(protocol::CUSTOM_LIGHT_MODE);
                perf.set_light_type(1);
                perf.write(&kb.h).map_err(io_error)?;
            }
            let mut diy = protocol::Diy::read(&kb.h).map_err(io_error)?;
            let message = match index {
                Some(index) => {
                    diy.set(index, color)?;
                    format!("{} = #{}", protocol::KEY_NAMES[index], hex(&color))
                }
                None => {
                    diy.fill(color);
                    format!("全部灯珠 = #{}", hex(&color))
                }
            };
            diy.write(&kb.h).map_err(io_error)?;
            Ok((message, Some(kb_state_value(kb)?)))
        }
        "backup" => {
            let path = request.get("path").and_then(Value::as_str).map(Path::new);
            let (path, len) = save_keyboard_backup(kb, path)?;
            Ok((
                format!("已保存 {len} 字节到 {}", path.display()),
                Some(kb_state_value(kb)?),
            ))
        }
        other => Err(format!("键盘不支持方法: {other}")),
    }
}

pub fn run(kb: &Keyboard, command: &str, args: &[String], opts: &Options) -> R {
    match command {
        "info" => kb_info(kb),
        "show" => kb_show(kb),
        "status" => kb_status(kb, opts.json),
        "battery" => kb_battery(kb),
        "light" => kb_light(kb, args),
        "performance" => kb_performance(kb, args),
        "keys" => kb_keys(kb, args, opts.json),
        "key" => kb_key(kb, args),
        "rgb" => kb_rgb(kb, args),
        "backup" => kb_backup(kb, args),
        "restore" => kb_restore(kb, args),
        "raw" => kb_raw(kb, args),
        "rate" => kb_rate(kb, args),
        "sleep" => kb_sleep(kb, args),
        "dpi" | "stage" | "debounce" | "lod" | "profile" => {
            Err("这是鼠标命令，当前连接的是键盘".into())
        }
        "mode" => Err("这是耳机命令，但当前连接的是键盘；用 --headset 选择耳机".into()),
        other => Err(format!("未知命令: {other}\n运行 `mchose help` 查看用法")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_rpc_state_has_the_fields_the_gui_expects() {
        let h = HidRaw::open(Path::new("/dev/null")).unwrap();
        let node = Node {
            dev: PathBuf::from("/dev/hidraw7"),
            vid: 0x258a,
            pid: 0x010c,
            name: "BY Tech K99 V2".into(),
            descriptor: Vec::new(),
        };
        let kb = Keyboard { h, node };
        let mut perf_data = vec![0u8; protocol::PERF_LEN];
        perf_data[1] = 3; // 1000 Hz
        perf_data[3] = 2; // standard latency
        perf_data[10] = 2; // breathing
        perf_data[24] = 6; // 3 minutes
        perf_data[60] = 42; // brightness of mode 2
        perf_data[61] = 0x12; // speed 1
        let perf = protocol::Performance::from_raw(perf_data).unwrap();
        let mut light_data = vec![0u8; protocol::LIGHT_LEN];
        light_data[42..45].copy_from_slice(&[0xff, 0x00, 0x00]);
        let light = protocol::Light::from_raw(light_data).unwrap();

        let value = kb_state_from(&kb, 100, 0x11, &perf, &light);
        assert_eq!(value["kind"].as_str(), Some("keyboard"));
        assert_eq!(value["name"].as_str(), Some("K99 V2"));
        assert_eq!(value["battery"].as_u64(), Some(100));
        assert_eq!(value["charging"].as_bool(), Some(true));
        assert_eq!(value["light_mode"].as_u64(), Some(2));
        assert_eq!(value["brightness"].as_u64(), Some(42));
        assert_eq!(value["light_speed"].as_u64(), Some(1));
        assert_eq!(value["light_color"].as_str(), Some("#ff0000"));
        assert_eq!(value["rate_hz"].as_u64(), Some(1000));
        assert_eq!(value["sleep_minutes"].as_u64(), Some(3));
        assert_eq!(value["latency"].as_str(), Some("standard"));
        assert_eq!(value["key_count"].as_u64(), Some(113));
        assert_eq!(value["key_names"].as_array().unwrap().len(), 113);
        assert_eq!(value["key_layers"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn key_targets_start_with_reset_and_cover_the_function_table() {
        let targets = key_targets_value();
        let targets = targets.as_array().unwrap();
        assert_eq!(targets[0]["name"].as_str(), Some("默认"));
        assert_eq!(targets[0]["value"].as_str(), Some("00 00 00 00"));
        assert_eq!(targets.len(), protocol::FUNCTIONS.len() + 1);
        assert!(
            targets
                .iter()
                .any(|target| target["name"].as_str() == Some("A")
                    && target["value"].as_str() == Some("00 00 00 04"))
        );
    }

    #[test]
    fn key_layer_parameter_defaults_to_default_and_rejects_out_of_range() {
        assert_eq!(request_key_layer(&json!({})).unwrap(), 0);
        assert_eq!(request_key_layer(&json!({"layer": 2})).unwrap(), 2);
        assert!(request_key_layer(&json!({"layer": 3})).is_err());
        assert!(request_key_layer(&json!({"layer": "Default"})).is_err());
    }
}

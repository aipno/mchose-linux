//! mchose: userspace Linux configurator for MCHOSE gaming mice.
//!
//! The mouse stores its settings itself. This tool only talks to the vendor
//! HID collection over hidraw; there is no kernel driver and no daemon.

mod hidraw;
mod model;
mod protocol;

use hidraw::{HidRaw, Node};
use model::Model;
use protocol::{Config, DPI_STAGES, Identity};
use serde_json::{Value, json};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const USAGE: &str = "\
mchose - 在 Linux 上配置迈从（MCHOSE）游戏鼠标

  mchose devices                 列出支持配置接口的 hidraw 节点
  mchose info                    型号、固件、电量、连接方式和当前设置
  mchose show [--raw]            当前 DPI 档位、回报率、去抖、休眠
  mchose status [--json]         供 GUI/脚本使用的状态，--json 输出机器可读格式
  mchose serve                   stdio JSON-RPC 常驻服务，GUI 使用
  mchose battery                 只输出电量，适合脚本/状态栏

  mchose dpi <值>                修改当前 DPI 档位
  mchose dpi <值> --stage N      修改第 N 档（0-5），不切换档位
  mchose dpi --list a,b,c,d,e,f  一次写入六档
  mchose stage <0-5>             切换当前 DPI 档位
  mchose rate <hz>               125 500 1000 2000 4000 8000
  mchose debounce <ms>           按键去抖，单位毫秒
  mchose sleep <分钟>            0 表示不休眠
  mchose lod <0.7|1|2>           抬起高度，单位 mm（写入后缓存，鼠标不回读）
  mchose profile <0-2>           切换板载配置

  mchose backup [文件]           备份 63 字节配置块
  mchose restore <文件>          写回配置块
  mchose raw <11|12> <hex...>    发一帧原始数据并打印回复

选项:
  --device /dev/hidrawN          跳过自动探测

说明:
  首次写操作前会把原始配置保存到 ~/.local/state/mchose/config.original.bin。
  普通用户需要 udev 规则才能读写 hidraw；安装方法见 README。
";

type R<T = ()> = Result<T, String>;

struct Device {
    h: HidRaw,
    node: Node,
    id: Identity,
    model: Model,
    version: String,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mchose: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> R {
    let mut args = args.to_vec();
    let explicit = take_option(&mut args, "--device");
    let raw_flag = take_flag(&mut args, "--raw");
    let json_flag = take_flag(&mut args, "--json");
    let stage_opt = take_option(&mut args, "--stage");
    let list_opt = take_option(&mut args, "--list");

    let command = args.first().map(String::as_str).unwrap_or("info");
    match command {
        "-h" | "--help" | "help" => {
            print!("{USAGE}");
            return Ok(());
        }
        "devices" => return devices(),
        "serve" => return serve(explicit.as_deref()),
        _ => {}
    }

    let dev = open(explicit.as_deref())?;
    match command {
        "info" => info(&dev),
        "show" => show(&dev, raw_flag),
        "status" => status(&dev, json_flag),
        "battery" => battery(&dev),
        "dpi" => dpi(&dev, &args, stage_opt.as_deref(), list_opt.as_deref()),
        "stage" => stage(&dev, &args),
        "rate" => rate(&dev, &args),
        "debounce" => debounce(&dev, &args),
        "sleep" => sleep_minutes(&dev, &args),
        "lod" => lod(&dev, &args),
        "profile" => profile(&dev, &args),
        "backup" => backup(&dev, &args),
        "restore" => restore(&dev, &args),
        "raw" => raw(&dev, &args),
        other => Err(format!("未知命令: {other}\n运行 `mchose help` 查看用法")),
    }
}

// ------------------------------------------------------------------ helpers

fn take_option(args: &mut Vec<String>, name: &str) -> Option<String> {
    if let Some(i) = args.iter().position(|a| a == name) {
        if i + 1 < args.len() {
            let value = args.remove(i + 1);
            args.remove(i);
            return Some(value);
        }
        args.remove(i);
        return None;
    }
    let prefix = format!("{name}=");
    if let Some(i) = args.iter().position(|a| a.starts_with(&prefix)) {
        let value = args[i][prefix.len()..].to_string();
        args.remove(i);
        return Some(value);
    }
    None
}

fn take_flag(args: &mut Vec<String>, name: &str) -> bool {
    if let Some(i) = args.iter().position(|a| a == name) {
        args.remove(i);
        true
    } else {
        false
    }
}

fn num<T: std::str::FromStr>(value: Option<&String>, what: &str) -> R<T> {
    value
        .ok_or_else(|| format!("缺少参数: {what}"))?
        .parse()
        .map_err(|_| format!("参数格式不对: {what}"))
}

fn io_error(e: io::Error) -> String {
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

fn link_name(mode: u8) -> &'static str {
    match mode {
        0 => "USB 有线",
        1 => "2.4 GHz",
        2 => "蓝牙",
        _ => "未知连接",
    }
}

fn dpi_index(cfg: &Config) -> usize {
    let i = cfg.dpi_index() as usize;
    if i < DPI_STAGES { i } else { 0 }
}

fn state_dir() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state")
        })
        .join("mchose")
}

fn auto_backup(dev: &Device) -> R {
    let path = state_dir().join("config.original.bin");
    if path.exists() {
        return Ok(());
    }
    let cfg = Config::read(&dev.h).map_err(io_error)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("无法创建 {}: {e}", dir.display()))?;
    }
    fs::write(&path, cfg.body).map_err(|e| format!("无法写入 {}: {e}", path.display()))?;
    eprintln!("已保存原始配置: {}", path.display());
    Ok(())
}

fn store_lod(index: u8) {
    let path = state_dir().join("lod");
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(path, index.to_string());
}

fn stored_lod() -> Option<u8> {
    fs::read_to_string(state_dir().join("lod"))
        .ok()
        .and_then(|s| s.trim().parse().ok())
}

fn check_dpi(model: &Model, value: u16) -> R {
    if value < 50 || value > model.dpi_max {
        Err(format!("DPI 必须在 50..={} 之间", model.dpi_max))
    } else {
        Ok(())
    }
}

// ------------------------------------------------------------------- device

fn open(explicit: Option<&str>) -> R<Device> {
    if let Some(path) = explicit {
        let h = HidRaw::open(Path::new(path)).map_err(io_error)?;
        let id = protocol::identity(&h).map_err(io_error)?;
        let node = hidraw::nodes()
            .map_err(io_error)?
            .into_iter()
            .find(|n| n.dev == Path::new(path))
            .unwrap_or(Node {
                dev: PathBuf::from(path),
                vid: id.vid,
                pid: 0,
                name: String::new(),
                descriptor: Vec::new(),
            });
        let model = model::identify(node.pid, id.pid)
            .copied()
            .unwrap_or_else(|| model::fallback(if node.vid != 0 { node.vid } else { id.vid }));
        let version = protocol::version_string(&h).unwrap_or_default();
        return Ok(Device {
            h,
            node,
            id,
            model,
            version,
        });
    }

    let nodes = hidraw::candidates().map_err(io_error)?;
    let mut failures = Vec::new();
    for node in nodes {
        let h = match HidRaw::open(&node.dev) {
            Ok(h) => h,
            Err(e) => {
                failures.push(format!("{}: {}", node.dev.display(), io_error(e)));
                continue;
            }
        };
        match protocol::identity(&h) {
            Ok(id) => {
                if id.connect_mode == 1 && !id.connected {
                    failures.push(format!("{}: 接收器在线，但鼠标未连接", node.dev.display()));
                    continue;
                }
                let model = model::identify(node.pid, id.pid)
                    .copied()
                    .unwrap_or_else(|| model::fallback(node.vid));
                let version = protocol::version_string(&h).unwrap_or_default();
                return Ok(Device {
                    h,
                    node,
                    id,
                    model,
                    version,
                });
            }
            Err(e) => failures.push(format!("{}: {}", node.dev.display(), io_error(e))),
        }
    }

    if failures.is_empty() {
        Err("没有找到迈从鼠标。请确认接收器已插好，或鼠标已用 USB 线连接。".into())
    } else {
        Err(format!("没有可用的迈从鼠标:\n  {}", failures.join("\n  ")))
    }
}

fn devices() -> R {
    let nodes = hidraw::candidates().map_err(io_error)?;
    if nodes.is_empty() {
        println!("没有找到带 0xFF01 厂商配置接口的迈从设备。");
        return Ok(());
    }
    for n in nodes {
        println!(
            "{}  {:04x}:{:04x}  {}",
            n.dev.display(),
            n.vid,
            n.pid,
            n.name
        );
    }
    println!("\n用 `mchose info` 读取第一个能响应的设备。");
    Ok(())
}

// ------------------------------------------------------------------ queries

fn info(dev: &Device) -> R {
    let version = &dev.version;
    println!("{}", dev.model.name);
    println!(
        "  接口      {:04x}:{:04x}  {}",
        dev.node.vid,
        dev.node.pid,
        dev.node.dev.display()
    );
    println!("  机体      {:04x}:{:04x}", dev.id.vid, dev.id.pid);
    if version.is_empty() {
        println!("  固件      未知 (0x{:08x})", dev.id.firmware);
    } else {
        println!("  固件      {version}");
    }
    println!(
        "  连接      {}{}",
        link_name(dev.id.connect_mode),
        if dev.id.connected {
            ""
        } else {
            "（鼠标休眠）"
        }
    );
    println!(
        "  电量      {}%{}",
        dev.id.battery,
        if dev.id.charging != 0 {
            "（充电中）"
        } else {
            ""
        }
    );

    match Config::read(&dev.h) {
        Ok(cfg) => {
            let stage = dpi_index(&cfg);
            println!(
                "  DPI       {}（第 {}/{} 档）",
                cfg.dpi(stage),
                stage + 1,
                cfg.enabled_stages()
            );
            match model::rate_hz(&dev.model, cfg.rate_index()) {
                Some(hz) => println!("  回报率    {hz} Hz"),
                None => println!("  回报率    索引 {}", cfg.rate_index()),
            }
            println!("  去抖      {} ms", cfg.debounce_ms());
            println!("  休眠      {}", sleep_text(cfg.sleep_minutes()));
            println!("  配置      {}", cfg.profile() + 1);
        }
        Err(e) => println!("  设置      读取失败: {}", io_error(e)),
    }
    Ok(())
}

fn show(dev: &Device, raw_flag: bool) -> R {
    let cfg = Config::read(&dev.h).map_err(io_error)?;
    if raw_flag {
        println!("{}", protocol::hex(&cfg.body));
        return Ok(());
    }

    let stage = dpi_index(&cfg);
    print!("DPI 档位  ");
    for i in 0..DPI_STAGES {
        let value = cfg.dpi(i);
        if i == stage {
            print!("[{value}]");
        } else {
            print!(" {value} ");
        }
    }
    println!();
    match model::rate_hz(&dev.model, cfg.rate_index()) {
        Some(hz) => println!("回报率    {hz} Hz"),
        None => println!("回报率    索引 {}", cfg.rate_index()),
    }
    println!("去抖      {} ms", cfg.debounce_ms());
    println!("休眠      {}", sleep_text(cfg.sleep_minutes()));
    println!("配置      {}", cfg.profile() + 1);
    println!("传感器    0x{:02x}", cfg.sensor());
    if dev.model.lod_in_sensor {
        match model::lod_label(&dev.model, cfg.sensor() & 0x03) {
            Some(label) => println!("抬起高度  {label}"),
            None => println!("抬起高度  未知"),
        }
    } else {
        match stored_lod().and_then(|i| model::lod_label(&dev.model, i)) {
            Some(label) => println!("抬起高度  {label}（最后写入值，鼠标不回读）"),
            None => println!("抬起高度  未知（写入后才会记录）"),
        }
    }
    Ok(())
}

fn state_value(dev: &Device) -> R<Value> {
    let cfg = Config::read(&dev.h).map_err(io_error)?;
    Ok(state_from(dev, &cfg))
}

fn state_from(dev: &Device, cfg: &Config) -> Value {
    let firmware = if dev.version.is_empty() {
        format!("0x{:08x}", dev.id.firmware)
    } else {
        dev.version.clone()
    };
    let stage = dpi_index(cfg);
    let rate_hz = model::rate_hz(&dev.model, cfg.rate_index());
    let lod_index = if dev.model.lod_in_sensor {
        Some(cfg.sensor() & 0x03)
    } else {
        stored_lod()
    };
    let lod = lod_index.and_then(|i| dev.model.lods.iter().find(|l| l.index == i));

    json!({
        "name": dev.model.name,
        "firmware": firmware,
        "connection": link_name(dev.id.connect_mode),
        "connected": dev.id.connected,
        "battery": dev.id.battery,
        "charging": dev.id.charging != 0,
        "interface_vid": format!("0x{:04x}", dev.node.vid),
        "interface_pid": format!("0x{:04x}", dev.node.pid),
        "body_vid": format!("0x{:04x}", dev.id.vid),
        "body_pid": format!("0x{:04x}", dev.id.pid),
        "device": dev.node.dev.display().to_string(),
        "profile": cfg.profile(),
        "dpi": cfg.dpi_values().to_vec(),
        "active_stage": stage,
        "enabled_stages": cfg.enabled_stages(),
        "dpi_max": dev.model.dpi_max,
        "rate_hz": rate_hz,
        "rate_index": cfg.rate_index(),
        "rates": dev.model.rates,
        "debounce_ms": cfg.debounce_ms(),
        "sleep_minutes": cfg.sleep_minutes(),
        "lod_index": lod_index,
        "lod_mm": lod.map(|l| l.mm),
        "lod_label": lod.map(|l| l.label).unwrap_or("unknown"),
        "sensor": cfg.sensor(),
        "lods": dev.model.lods.iter()
            .map(|l| json!({"index": l.index, "mm": l.mm, "label": l.label}))
            .collect::<Vec<_>>(),
    })
}

fn status(dev: &Device, as_json: bool) -> R {
    let value = state_value(dev)?;
    if as_json {
        println!(
            "{}",
            serde_json::to_string(&value).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    let dpi = value["dpi"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| v.as_u64().unwrap_or(0).to_string())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    let rate = match value["rate_hz"].as_u64() {
        Some(hz) => format!("{hz} Hz"),
        None => format!("index {}", value["rate_index"].as_u64().unwrap_or(0)),
    };
    println!(
        "{}  {}  {}%{}  fw {}",
        value["name"].as_str().unwrap_or(""),
        value["connection"].as_str().unwrap_or(""),
        value["battery"].as_u64().unwrap_or(0),
        if value["charging"].as_bool().unwrap_or(false) {
            " 充电中"
        } else {
            ""
        },
        value["firmware"].as_str().unwrap_or("")
    );
    println!(
        "DPI {}  rate {}  debounce {} ms  sleep {}  lod {}  profile {}",
        dpi,
        rate,
        value["debounce_ms"].as_u64().unwrap_or(0),
        sleep_text(value["sleep_minutes"].as_u64().unwrap_or(0) as u8),
        value["lod_label"].as_str().unwrap_or("unknown"),
        value["profile"].as_u64().unwrap_or(0) + 1
    );
    Ok(())
}

fn req_u64(request: &Value, key: &str) -> R<u64> {
    request
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("缺少参数或类型不对: {key}"))
}

fn req_f64(request: &Value, key: &str) -> R<f64> {
    request
        .get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| format!("缺少参数或类型不对: {key}"))
}

fn respond_ok(id: Value, message: &str, state: Option<Value>) {
    let mut response = json!({"id": id, "ok": true, "message": message});
    if let Some(state) = state {
        response["state"] = state;
    }
    println!("{response}");
    let _ = io::stdout().flush();
}

fn respond_error(id: Value, error: &str) {
    println!("{}", json!({"id": id, "ok": false, "error": error}));
    let _ = io::stdout().flush();
}

/// Long-lived JSON Lines server. One request per line on stdin, one response
/// per line on stdout. Logs stay on stderr so the stream stays parsable.
fn serve(explicit: Option<&str>) -> R {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut line = String::new();
    let mut device: Option<Device> = None;

    loop {
        line.clear();
        let read = reader
            .read_line(&mut line)
            .map_err(|e| format!("读取 stdin 失败: {e}"))?;
        if read == 0 {
            break;
        }

        let request: Value = match serde_json::from_str(&line) {
            Ok(value) => value,
            Err(e) => {
                respond_error(Value::Null, &format!("JSON 解析失败: {e}"));
                continue;
            }
        };
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let method = request.get("method").and_then(Value::as_str).unwrap_or("");
        if method.is_empty() {
            respond_error(id, "缺少 method");
            continue;
        }

        match serve_dispatch(&mut device, explicit, method, &request) {
            Ok((message, state)) => respond_ok(id, &message, state),
            Err(e) => respond_error(id, &e),
        }
    }
    Ok(())
}

fn serve_dispatch(
    device: &mut Option<Device>,
    explicit: Option<&str>,
    method: &str,
    request: &Value,
) -> R<(String, Option<Value>)> {
    if method == "ping" {
        return Ok(("pong".into(), None));
    }
    if device.is_none() {
        *device = Some(open(explicit)?);
    }
    let result = {
        let dev = device.as_mut().expect("device was just opened");
        serve_command(dev, method, request)
    };
    match result {
        Ok(value) => Ok(value),
        Err(error) => {
            // Drop the handle so the next request re-opens after sleep,
            // unplug/replug, or a transient I/O failure.
            *device = None;
            Err(error)
        }
    }
}

fn serve_command(dev: &mut Device, method: &str, request: &Value) -> R<(String, Option<Value>)> {
    match method {
        "status" | "refresh" => {
            let id = protocol::identity(&dev.h).map_err(io_error)?;
            dev.id = id;
            Ok(("已刷新".into(), Some(state_value(dev)?)))
        }
        "setDpi" => {
            let (message, cfg) =
                if let Some(values) = request.get("values").and_then(Value::as_array) {
                    if values.len() != DPI_STAGES {
                        return Err(format!("需要正好 {DPI_STAGES} 个 DPI 值"));
                    }
                    let mut array = [0u16; DPI_STAGES];
                    for (i, value) in values.iter().enumerate() {
                        array[i] = value
                            .as_u64()
                            .ok_or_else(|| "DPI 值必须是整数".to_string())?
                            as u16;
                    }
                    let cfg = apply_dpi_values(dev, &array)?;
                    let message = format!(
                        "DPI 档位 {}",
                        cfg.dpi_values()
                            .iter()
                            .map(u16::to_string)
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                    (message, cfg)
                } else {
                    let stage = req_u64(request, "stage")? as usize;
                    let value = req_u64(request, "value")? as u16;
                    let (cfg, stage) = apply_dpi_value(dev, Some(stage), value)?;
                    (format!("第 {} 档 = {} DPI", stage + 1, cfg.dpi(stage)), cfg)
                };
            Ok((message, Some(state_from(dev, &cfg))))
        }
        "setStage" => {
            let stage = req_u64(request, "stage")? as u8;
            let cfg = apply_stage(dev, stage)?;
            Ok((
                format!("当前第 {} 档 = {} DPI", stage + 1, cfg.dpi(stage as usize)),
                Some(state_from(dev, &cfg)),
            ))
        }
        "setRate" => {
            let hz = req_u64(request, "hz")? as u32;
            let cfg = apply_rate(dev, hz)?;
            Ok((format!("回报率 = {hz} Hz"), Some(state_from(dev, &cfg))))
        }
        "setDebounce" => {
            let ms = req_u64(request, "ms")? as u8;
            let cfg = apply_debounce(dev, ms)?;
            Ok((
                format!("去抖 = {} ms", cfg.debounce_ms()),
                Some(state_from(dev, &cfg)),
            ))
        }
        "setSleep" => {
            let minutes = req_u64(request, "minutes")? as u8;
            let cfg = apply_sleep(dev, minutes)?;
            Ok((
                format!("休眠 = {}", sleep_text(cfg.sleep_minutes())),
                Some(state_from(dev, &cfg)),
            ))
        }
        "setLod" => {
            let mm = req_f64(request, "mm")? as f32;
            let (label, cfg) = apply_lod(dev, mm)?;
            Ok((format!("抬起高度 = {label}"), Some(state_from(dev, &cfg))))
        }
        "setProfile" => {
            let profile = req_u64(request, "profile")? as u8;
            let cfg = apply_profile(dev, profile)?;
            Ok((
                format!("配置 = {}", cfg.profile() + 1),
                Some(state_from(dev, &cfg)),
            ))
        }
        "backup" => {
            let path = request.get("path").and_then(Value::as_str).map(Path::new);
            let (path, len) = save_backup(dev, path)?;
            Ok((
                format!("已保存 {len} 字节到 {}", path.display()),
                Some(state_value(dev)?),
            ))
        }
        other => Err(format!("未知方法: {other}")),
    }
}

fn battery(dev: &Device) -> R {
    if dev.id.charging != 0 {
        println!("{}% 充电中", dev.id.battery);
    } else {
        println!("{}%", dev.id.battery);
    }
    Ok(())
}

fn sleep_text(minutes: u8) -> String {
    if minutes == 0 {
        "关闭".into()
    } else {
        format!("{minutes} 分钟")
    }
}

// ------------------------------------------------------------------- writes

fn apply_dpi_values(dev: &Device, values: &[u16; DPI_STAGES]) -> R<Config> {
    for value in values {
        check_dpi(&dev.model, *value)?;
    }
    auto_backup(dev)?;
    let mut cfg = Config::read(&dev.h).map_err(io_error)?;
    for (i, value) in values.iter().enumerate() {
        cfg.set_dpi(i, *value);
    }
    cfg.set_enabled_stages(DPI_STAGES as u8);
    protocol::write_dpi(&dev.h, &cfg, cfg.usb_dpi_index(), cfg.dpi_index()).map_err(io_error)?;
    protocol::confirm(&dev.h, &cfg).map_err(io_error)
}

fn apply_dpi_value(dev: &Device, stage: Option<usize>, value: u16) -> R<(Config, usize)> {
    check_dpi(&dev.model, value)?;
    if stage.is_some_and(|stage| stage >= DPI_STAGES) {
        return Err("DPI 档位需要 0-5".into());
    }
    auto_backup(dev)?;
    let mut cfg = Config::read(&dev.h).map_err(io_error)?;
    let stage = stage.unwrap_or_else(|| dpi_index(&cfg));
    cfg.set_dpi(stage, value);
    if stage >= cfg.enabled_stages() as usize {
        cfg.set_enabled_stages((stage + 1) as u8);
    }
    protocol::write_dpi(&dev.h, &cfg, cfg.usb_dpi_index(), cfg.dpi_index()).map_err(io_error)?;
    let got = protocol::confirm(&dev.h, &cfg).map_err(io_error)?;
    Ok((got, stage))
}

fn apply_stage(dev: &Device, n: u8) -> R<Config> {
    if n as usize >= DPI_STAGES {
        return Err("stage 需要 0-5".into());
    }
    auto_backup(dev)?;
    let mut cfg = Config::read(&dev.h).map_err(io_error)?;
    cfg.body[1] = (cfg.body[1] & 0xF0) | n;
    cfg.body[2] = (cfg.body[2] & 0xF0) | n;
    protocol::write_dpi(&dev.h, &cfg, n, n).map_err(io_error)?;
    protocol::confirm(&dev.h, &cfg).map_err(io_error)
}

fn apply_rate(dev: &Device, hz: u32) -> R<Config> {
    let index = model::rate_index(&dev.model, hz).ok_or_else(|| {
        format!(
            "{hz} Hz 不在该型号支持的档位里（{}）",
            dev.model
                .rates
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        )
    })?;
    auto_backup(dev)?;
    protocol::write_rate(&dev.h, index, index).map_err(io_error)?;
    protocol::confirm_rate(&dev.h, index).map_err(io_error)
}

fn apply_debounce(dev: &Device, ms: u8) -> R<Config> {
    if ms > 30 {
        return Err("去抖范围是 0-30 ms".into());
    }
    auto_backup(dev)?;
    let mut cfg = Config::read(&dev.h).map_err(io_error)?;
    cfg.set_debounce_ms(ms);
    protocol::write_debounce(&dev.h, ms).map_err(io_error)?;
    protocol::confirm(&dev.h, &cfg).map_err(io_error)
}

fn apply_sleep(dev: &Device, minutes: u8) -> R<Config> {
    if minutes > 60 {
        return Err("休眠范围是 0-60 分钟".into());
    }
    auto_backup(dev)?;
    let mut cfg = Config::read(&dev.h).map_err(io_error)?;
    cfg.set_sleep_minutes(minutes);
    protocol::write_sleep(&dev.h, minutes).map_err(io_error)?;
    protocol::confirm(&dev.h, &cfg).map_err(io_error)
}

fn apply_lod(dev: &Device, mm: f32) -> R<(&'static str, Config)> {
    let lod = model::lod_for_mm(&dev.model, mm).ok_or_else(|| {
        format!(
            "该型号的 LOD 档位: {}",
            dev.model
                .lods
                .iter()
                .map(|l| l.label)
                .collect::<Vec<_>>()
                .join(" ")
        )
    })?;
    auto_backup(dev)?;
    let cfg = Config::read(&dev.h).map_err(io_error)?;
    let before = cfg.sensor();
    protocol::write_lod(&dev.h, &cfg, lod.index).map_err(io_error)?;
    sleep(Duration::from_millis(250));
    let after = Config::read(&dev.h).map_err(io_error)?;
    if dev.model.lod_in_sensor {
        let got = after.sensor() & 0x03;
        if got != lod.index {
            return Err(format!(
                "LOD 写入未生效: 期望索引 {}, 读到 {got}",
                lod.index
            ));
        }
    } else {
        store_lod(lod.index);
    }
    if (after.sensor() & !0x03) != (before & !0x03) {
        eprintln!(
            "警告: 传感器标志位从 0x{before:02x} 变成 0x{:02x}",
            after.sensor()
        );
    }
    Ok((lod.label, after))
}

fn apply_profile(dev: &Device, p: u8) -> R<Config> {
    if p > 2 {
        return Err("配置编号是 0-2".into());
    }
    auto_backup(dev)?;
    protocol::select_profile(&dev.h, p).map_err(io_error)?;
    sleep(Duration::from_millis(300));
    let cfg = Config::read(&dev.h).map_err(io_error)?;
    if cfg.profile() != p {
        return Err(format!("切换失败: 读到配置 {}", cfg.profile()));
    }
    Ok(cfg)
}

fn save_backup(dev: &Device, path: Option<&Path>) -> R<(PathBuf, usize)> {
    let cfg = Config::read(&dev.h).map_err(io_error)?;
    let path = path.map(Path::to_path_buf).unwrap_or_else(|| {
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        PathBuf::from(format!("mchose-config-{epoch}.bin"))
    });
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("无法创建 {}: {e}", dir.display()))?;
    }
    fs::write(&path, cfg.body).map_err(|e| format!("无法写入 {}: {e}", path.display()))?;
    Ok((path, cfg.body.len()))
}

fn dpi(dev: &Device, args: &[String], stage_opt: Option<&str>, list_opt: Option<&str>) -> R {
    if let Some(list) = list_opt {
        let values: Vec<u16> = list
            .split(',')
            .map(|s| {
                s.trim()
                    .parse::<u16>()
                    .map_err(|_| format!("DPI 列表格式不对: {list}"))
            })
            .collect::<Result<_, _>>()?;
        if values.len() != DPI_STAGES {
            return Err(format!("需要正好 {DPI_STAGES} 个 DPI 值"));
        }
        let mut array = [0u16; DPI_STAGES];
        array.copy_from_slice(&values);
        let got = apply_dpi_values(dev, &array)?;
        println!(
            "DPI 档位  {}",
            got.dpi_values()
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        );
        return Ok(());
    }

    let value: u16 = num(args.get(1), "dpi <值>")?;
    let stage = match stage_opt {
        Some(s) => Some(
            s.parse::<usize>()
                .map_err(|_| "--stage 需要 0-5".to_string())?,
        ),
        None => None,
    };
    let (got, stage) = apply_dpi_value(dev, stage, value)?;
    println!("第 {} 档 = {} DPI", stage + 1, got.dpi(stage));
    Ok(())
}

fn stage(dev: &Device, args: &[String]) -> R {
    let n: u8 = num(args.get(1), "stage <0-5>")?;
    let got = apply_stage(dev, n)?;
    println!("当前第 {} 档 = {} DPI", n + 1, got.dpi(n as usize));
    Ok(())
}

fn rate(dev: &Device, args: &[String]) -> R {
    let hz: u32 = num(args.get(1), "rate <hz>")?;
    apply_rate(dev, hz)?;
    println!("回报率 = {hz} Hz");
    Ok(())
}

fn debounce(dev: &Device, args: &[String]) -> R {
    let ms: u8 = num(args.get(1), "debounce <ms>")?;
    let got = apply_debounce(dev, ms)?;
    println!("去抖 = {} ms", got.debounce_ms());
    Ok(())
}

fn sleep_minutes(dev: &Device, args: &[String]) -> R {
    let minutes: u8 = num(args.get(1), "sleep <分钟>")?;
    let got = apply_sleep(dev, minutes)?;
    println!("休眠 = {}", sleep_text(got.sleep_minutes()));
    Ok(())
}

fn lod(dev: &Device, args: &[String]) -> R {
    let mm: f32 = num(args.get(1), "lod <0.7|1|2>")?;
    let (label, _) = apply_lod(dev, mm)?;
    println!("抬起高度 = {label}");
    Ok(())
}

fn profile(dev: &Device, args: &[String]) -> R {
    let p: u8 = num(args.get(1), "profile <0-2>")?;
    let got = apply_profile(dev, p)?;
    println!("配置 = {}", got.profile() + 1);
    Ok(())
}

fn backup(dev: &Device, args: &[String]) -> R {
    let path = args.get(1).map(PathBuf::from);
    let (path, len) = save_backup(dev, path.as_deref())?;
    println!("已保存 {len} 字节到 {}", path.display());
    Ok(())
}

fn restore(dev: &Device, args: &[String]) -> R {
    let path = args.get(1).ok_or("用法: mchose restore <文件>")?;
    let data = fs::read(path).map_err(|e| format!("无法读取 {path}: {e}"))?;
    if data.len() != protocol::CONFIG_LEN {
        return Err(format!(
            "{path} 是 {} 字节，需要 {} 字节",
            data.len(),
            protocol::CONFIG_LEN
        ));
    }
    let mut body = [0u8; protocol::CONFIG_LEN];
    body.copy_from_slice(&data);
    let cfg = Config { body };
    auto_backup(dev)?;
    cfg.write(&dev.h).map_err(io_error)?;
    protocol::confirm(&dev.h, &cfg).map_err(io_error)?;
    println!("已恢复配置: {path}");
    Ok(())
}

fn raw(dev: &Device, args: &[String]) -> R {
    let report = match args.get(1).map(String::as_str) {
        Some("11") | Some("0x11") => protocol::SHORT,
        Some("12") | Some("0x12") => protocol::LONG,
        _ => return Err("用法: mchose raw <11|12> <hex...>".into()),
    };
    let body: Vec<u8> = args[2..]
        .iter()
        .map(|s| {
            u8::from_str_radix(s.trim_start_matches("0x"), 16)
                .map_err(|_| format!("不是十六进制字节: {s}"))
        })
        .collect::<Result<_, _>>()?;
    if body.is_empty() {
        return Err("至少要给一个命令字节".into());
    }
    if body.len() > protocol::payload_len(report) {
        return Err(format!("负载最多 {} 字节", protocol::payload_len(report)));
    }
    let reply = protocol::exchange(&dev.h, report, &body).map_err(io_error)?;
    println!("发送  {report:02x} {}", protocol::hex(&body));
    println!("回复  {}", protocol::hex(&reply));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_device() -> (Device, Config) {
        let h = HidRaw::open(Path::new("/dev/null")).unwrap();
        let node = Node {
            dev: PathBuf::from("/dev/hidraw2"),
            vid: 0x3837,
            pid: 0x1001,
            name: "K7 Ultra".into(),
            descriptor: Vec::new(),
        };
        let id = Identity {
            vid: 0x3837,
            pid: 0x4150,
            firmware: 0x0005_051c,
            connect_mode: 1,
            connected: true,
            battery: 28,
            charging: 0,
        };
        let mut cfg = Config {
            body: [0u8; protocol::CONFIG_LEN],
        };
        cfg.body[1] = 0x22;
        cfg.body[2] = 0x22;
        for (i, value) in [400u16, 800, 1600, 3200, 6400, 42000].iter().enumerate() {
            cfg.set_dpi(i, *value);
        }
        cfg.set_enabled_stages(6);
        cfg.body[17] = 0x01; // LOD 1 mm
        cfg.body[18] = 8;
        cfg.body[19] = 3;
        (
            Device {
                h,
                node,
                id,
                model: model::K7_ULTRA,
                version: "5.28.5.0".into(),
            },
            cfg,
        )
    }

    #[test]
    fn rpc_state_has_the_fields_the_gui_expects() {
        let (dev, cfg) = sample_device();
        let value = state_from(&dev, &cfg);
        assert_eq!(value["name"].as_str(), Some("K7 Ultra"));
        assert_eq!(value["firmware"].as_str(), Some("5.28.5.0"));
        assert_eq!(value["battery"].as_u64(), Some(28));
        assert_eq!(value["charging"].as_bool(), Some(false));
        assert_eq!(value["dpi"][2].as_u64(), Some(1600));
        assert_eq!(value["active_stage"].as_u64(), Some(2));
        assert_eq!(value["rate_hz"].as_u64(), Some(1000));
        assert_eq!(value["debounce_ms"].as_u64(), Some(8));
        assert_eq!(value["sleep_minutes"].as_u64(), Some(3));
        assert_eq!(value["lod_label"].as_str(), Some("1 mm"));
        assert_eq!(value["lods"].as_array().unwrap().len(), 3);
    }
}

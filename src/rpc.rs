//! Long-lived JSON Lines server: one request per stdin line, one response per
//! stdout line. Logs stay on stderr so the stream stays parsable.

use crate::device::{self, AnyDevice};
use crate::util::R;
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

pub fn serve(
    explicit: Option<&str>,
    force_keyboard: bool,
    force_mouse: bool,
    force_headset: bool,
) -> R {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut line = String::new();
    let mut device: Option<AnyDevice> = None;
    let mut explicit = explicit.map(str::to_string);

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

        match dispatch(
            &mut device,
            &mut explicit,
            force_keyboard,
            force_mouse,
            force_headset,
            method,
            &request,
        ) {
            Ok((message, state)) => respond_ok(id, &message, state),
            Err(e) => respond_error(id, &e),
        }
    }
    Ok(())
}

fn dispatch(
    device: &mut Option<AnyDevice>,
    explicit: &mut Option<String>,
    force_keyboard: bool,
    force_mouse: bool,
    force_headset: bool,
    method: &str,
    request: &Value,
) -> R<(String, Option<Value>)> {
    if method == "ping" {
        return Ok(("pong".into(), None));
    }
    if method == "selectDevice" {
        let path = request
            .get("path")
            .and_then(Value::as_str)
            .ok_or("缺少参数或类型不对: path")?;
        let mut opened = device::open(Some(path), false, false, false)?;
        let (_, state) = opened.rpc("status", &json!({}))?;
        *explicit = Some(path.to_string());
        *device = Some(opened);
        return Ok((format!("已切换设备: {path}"), state));
    }
    if device.is_none() {
        *device = Some(device::open(
            explicit.as_deref(),
            force_keyboard,
            force_mouse,
            force_headset,
        )?);
    }
    let result = device
        .as_mut()
        .expect("device was just opened")
        .rpc(method, request);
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

//! Shared command-line argument handling.

use crate::util::R;

/// Global flags removed from `argv` before the device modules see the command.
pub struct Options {
    pub raw: bool,
    pub json: bool,
    pub stage: Option<String>,
    pub list: Option<String>,
}

pub fn take_option(args: &mut Vec<String>, name: &str) -> Option<String> {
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

pub fn take_flag(args: &mut Vec<String>, name: &str) -> bool {
    if let Some(i) = args.iter().position(|a| a == name) {
        args.remove(i);
        true
    } else {
        false
    }
}

pub fn num<T: std::str::FromStr>(value: Option<&String>, what: &str) -> R<T> {
    value
        .ok_or_else(|| format!("缺少参数: {what}"))?
        .parse()
        .map_err(|_| format!("参数格式不对: {what}"))
}

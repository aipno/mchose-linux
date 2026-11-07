//! mchose: userspace Linux configurator for MCHOSE mice, keyboards and
//! headsets.
//!
//! The device stores its settings itself. This tool only talks to the vendor
//! HID collection over hidraw; there is no kernel driver and no daemon.

mod cli;
mod device;
mod headset;
mod hidraw;
mod keyboard;
mod model;
mod mouse;
mod rpc;
mod util;

use cli::{Options, take_flag, take_option};
use std::process::ExitCode;
use util::R;

const USAGE: &str = "\
mchose - 在 Linux 上配置迈从（MCHOSE）鼠标、键盘和耳机

  mchose devices                 列出支持配置接口的 hidraw 节点
  mchose info                    型号、电量、连接方式和当前设置
  mchose show [--raw]            鼠标：DPI、回报率、去抖、休眠；键盘：灯效、性能
  mchose status [--json]         供 GUI/脚本使用的状态，--json 输出机器可读格式
  mchose serve                   stdio JSON-RPC 常驻服务，GUI 使用
  mchose battery                 只输出电量，适合脚本/状态栏

鼠标:
  mchose dpi <值>                修改当前 DPI 档位
  mchose dpi <值> --stage N      修改第 N 档（0-5），不切换档位
  mchose dpi --list a,b,c,d,e,f  一次写入六档
  mchose stage <0-5>             切换当前 DPI 档位
  mchose rate <hz>               125 500 1000 2000 4000 8000
  mchose debounce <ms>           按键去抖，单位毫秒
  mchose sleep <分钟>            0 表示不休眠
  mchose lod <0.7|1|2>           抬起高度，单位 mm（写入后缓存，鼠标不回读）
  mchose profile <0-2>           切换板载配置

键盘:
  mchose light                   查看灯效、亮度、速度和颜色
  mchose light --mode 2          切换灯效（编号或名称）
  mchose light --brightness 60   亮度 0-100
  mchose light --speed 2         速度 0-4
  mchose light --color ff0000    当前灯效颜色
  mchose performance             查看回报率、休眠、延迟、Win 锁和 Mac 模式
  mchose performance --rate 1000 --sleep 5 --latency speed
  mchose performance --winlock on --mac off
  mchose keys [Default|Fn|Fn2]   列出按键层的 113 个映射
  mchose key <层> <按键> <目标>  改键，目标可以是功能名或 4 字节十六进制
  mchose rgb <RRGGBB> [--all|--key A]
                                 逐键 RGB（自动切到自定义灯效）
  mchose backup [文件]           备份键盘配置为 JSON
  mchose restore <文件>          恢复键盘配置

耳机（V9 PRO 等 BLK 系列 2.4G 耳机）:
  mchose mode                    查看音效模式
  mchose mode game1|game2|music  切换音效模式（也可用 0/1/2）
  mchose raw 55 <hex...>         发一帧 0x55 输出报告并打印回复
  mchose raw aa <hex...>         发一帧 0xAA feature 报告并打印回复

通用:
  mchose backup [文件]           鼠标备份 63 字节配置块；键盘备份 JSON
  mchose restore <文件>          写回备份
  mchose raw <hex...>            键盘发一帧 519 字节原始数据；鼠标用 <11|12>

选项:
  --device /dev/hidrawN          跳过自动探测
  --keyboard / --mouse / --headset
                                 同时连接时强制选择设备类型

说明:
  首次写操作前会把原始配置保存到 ~/.local/state/mchose/。
  普通用户需要 udev 规则才能读写 hidraw；安装方法见 README。
";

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
    let force_keyboard = take_flag(&mut args, "--keyboard");
    let force_mouse = take_flag(&mut args, "--mouse");
    let force_headset = take_flag(&mut args, "--headset");
    let forced = [force_keyboard, force_mouse, force_headset]
        .into_iter()
        .filter(|f| *f)
        .count();
    if forced > 1 {
        return Err("--keyboard、--mouse 和 --headset 只能选一个".into());
    }
    let opts = Options {
        raw: take_flag(&mut args, "--raw"),
        json: take_flag(&mut args, "--json"),
        stage: take_option(&mut args, "--stage"),
        list: take_option(&mut args, "--list"),
    };

    let command = args.first().map(String::as_str).unwrap_or("info");
    match command {
        "-h" | "--help" | "help" => {
            print!("{USAGE}");
            return Ok(());
        }
        "devices" => return device::devices(opts.json),
        "serve" => {
            return rpc::serve(
                explicit.as_deref(),
                force_keyboard,
                force_mouse,
                force_headset,
            );
        }
        _ => {}
    }

    let dev = device::open(
        explicit.as_deref(),
        force_keyboard,
        force_mouse,
        force_headset,
    )?;
    dev.run(command, &args, &opts)
}

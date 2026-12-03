# `mchose serve`：stdio JSON-RPC

GUI 不在每次点击时新起进程，而是启动一个常驻的 `mchose serve`，通过 stdin/stdout
逐行收发 JSON。stdout 只放协议消息，日志和警告都在 stderr。

## 启动

```sh
mchose serve
# 可选：mchose --device /dev/hidraw2 serve
```

进程读到 EOF 就退出。设备在第一次需要它的请求时才打开，之后复用同一个 hidraw 句柄；
某次请求失败会丢弃句柄，下次请求自动重开，便于处理鼠标休眠和接收器重插。

## 请求

每行一个 JSON 对象：

```json
{"id":1,"method":"status"}
{"id":2,"method":"setRate","hz":1000}
{"id":3,"method":"setDpi","values":[400,800,1600,3200,6400,42000]}
{"id":4,"method":"setLight","mode":2,"brightness":60,"speed":2,"color":"#ff0000"}
{"id":5,"method":"setPerformance","rate_hz":1000,"sleep_minutes":5,"latency":"speed","win_key_locked":false,"mac_mode":false}
{"id":6,"method":"selectDevice","path":"/dev/hidraw0"}
```

`id` 原样返回，由客户端生成。

GUI 用 `mchose devices --json` 获取可切换的设备列表：

```json
[
  {"kind": "mouse", "kind_label": "鼠标", "path": "/dev/hidraw5", "vid": "0x3837", "pid": "0x1001", "name": "RealTek MCHOSE K7 Ultra", "label": "鼠标 · RealTek MCHOSE K7 Ultra"},
  {"kind": "headset", "kind_label": "耳机", "path": "/dev/hidraw0", "vid": "0x291d", "pid": "0x385d", "name": "C-Media Electronics Inc MCHOSE V9 PRO", "label": "耳机 · C-Media Electronics Inc MCHOSE V9 PRO"}
]
```

## 方法

| 方法 | 参数 | 说明 |
| --- | --- | --- |
| `status` / `refresh` | 无 | 读取完整状态 |
| `selectDevice` | `path: string` | 切换到指定 hidraw 节点并返回新设备状态 |
| `setDpi` | `values: [u16;6]` | 一次写六档并启用六档 |
| `setDpi` | `stage: 0-5`, `value: u16` | 写单档，不切换当前档位 |
| `setStage` | `stage: 0-5` | 切换当前 DPI 档位 |
| `setRate` | `hz: 125/500/1000/2000/4000/8000` | 设置鼠标回报率 |
| `setDebounce` | `ms: 0-30` | 按键去抖 |
| `setSleep` | `minutes: 0-60` | 鼠标休眠时间，0 = 关闭 |
| `setLod` | `mm: 0.7/1/2` | 抬起高度 |
| `setProfile` | `profile: 0-2` | 切换板载配置 |
| `setLight` | `mode`, `brightness`, `speed`, `color` | 键盘灯效（`color` 为 `#RRGGBB`） |
| `setPerformance` | `rate_hz`, `sleep_minutes`, `latency`, `win_key_locked`, `mac_mode` | 键盘性能设置 |
| `keyMap` | `layer: 0-2` | 读取一个按键层（113 键）和可改键目标列表 |
| `setKey` | `layer`, `index`, `target` | 改键；`target` 是功能名（如 `A`）或 8 位十六进制编码 |
| `setRgb` | `color`, `all?` / `index?` | 逐键 RGB；`all: true` 写全部灯珠，`index` 写单个键，自动切到自定义灯效 |
| `setAudioMode` | `mode: "game1" / "game2" / "music"` | 耳机音效模式 |
| `backup` | `path?: string` | 鼠标备份 63 字节块；键盘备份 JSON |
| `ping` | 无 | 连通性检查，不需要设备 |

`serve` 接受与 CLI 相同的设备选择参数：

```sh
mchose --keyboard serve
mchose --mouse serve
mchose --headset serve
mchose --device /dev/hidraw7 serve
```

## 响应

成功：

```json
{
  "id": 2,
  "ok": true,
  "message": "回报率 = 1000 Hz",
  "state": {
    "kind": "mouse",
    "name": "K7 Ultra",
    "firmware": "5.28.5.0",
    "connection": "2.4 GHz",
    "connected": true,
    "battery": 28,
    "charging": false,
    "device": "/dev/hidraw2",
    "profile": 0,
    "dpi": [400, 800, 1600, 3200, 6400, 42000],
    "active_stage": 2,
    "enabled_stages": 6,
    "dpi_max": 42000,
    "rate_hz": 1000,
    "rate_index": 2,
    "rates": [125, 500, 1000, 2000, 4000, 8000],
    "debounce_ms": 8,
    "sleep_minutes": 3,
    "lod_index": 1,
    "lod_mm": 1,
    "lod_label": "1 mm",
    "sensor": 1,
    "lods": [
      {"index": 0, "mm": 0.7, "label": "0.7 mm"},
      {"index": 1, "mm": 1, "label": "1 mm"},
      {"index": 2, "mm": 2, "label": "2 mm"}
    ]
  }
}
```

失败：

```json
{"id": 2, "ok": false, "error": "回报率 = 3000 Hz 不在该型号支持的档位里（...）"}
```

键盘状态的 `kind` 是 `"keyboard"`，主要字段：

```json
{
  "kind": "keyboard",
  "name": "K99 V2",
  "connection": "USB 有线",
  "battery": 100,
  "charging": true,
  "light_mode": 2,
  "light_modes": [{"id": 0, "name": "关闭", "brightness_disabled": true, "speed_disabled": true, "color_disabled": true}],
  "brightness": 60,
  "light_speed": 2,
  "light_color": "#ff0000",
  "rate_hz": 1000,
  "rates": [250, 500, 1000],
  "sleep_minutes": 5,
  "sleep_options": [0, 1, 2, 3, 5, 10, 15, 30],
  "latency": "speed",
  "win_key_locked": false,
  "mac_mode": false,
  "key_count": 113,
  "key_names": ["Esc", "backquote", "Tab", "..."],
  "key_layers": ["Default", "Fn", "Fn2"]
}
```

`keyMap` 的响应在上面键盘状态的基础上多出这些字段：

```json
{
  "key_layer": 0,
  "key_layer_name": "Default",
  "key_map": [
    {"index": 0, "key": "Esc", "name": "Esc", "value": "00 00 00 29"},
    {"index": 9, "key": "A", "name": "A", "value": "00 00 00 04"}
  ],
  "key_targets": [
    {"name": "默认", "value": "00 00 00 00"},
    {"name": "A", "value": "00 00 00 04"},
    {"name": "left shift", "value": "00 02 00 00"}
  ]
}
```

`key_map` 是当前层的 113 个键位；`key_targets` 是 `setKey` 可接受的
功能名和对应编码。GUI 的改键面板直接使用这两个列表，逐键 RGB 面板从
`key_names` 生成灯珠下拉框。

耳机状态的 `kind` 是 `"headset"`，主要字段：

```json
{
  "kind": "headset",
  "name": "V9 PRO",
  "firmware": "耳机 0036 · 接收器 0012",
  "headset_firmware": "0036",
  "receiver_firmware": "0012",
  "connection": "2.4 GHz",
  "connected": true,
  "battery": 85,
  "charging": true,
  "charge_status": "充电中",
  "sleep": false,
  "audio_mode": "music",
  "audio_mode_index": 2,
  "audio_modes": [
    {"id": "game1", "name": "游戏模式1", "value": 0},
    {"id": "game2", "name": "游戏模式2", "value": 1},
    {"id": "music", "name": "音乐模式", "value": 2}
  ]
}
```

所有写方法成功后都会 `confirm` 回读，再返回最新的 `state`，所以 GUI 不需要额外发一次
`status`。`status` / `refresh` 会重新读设备信息，因此电量、充电和连接状态会更新；
其他方法复用当前会话里的 identity。GUI 客户端给每个请求设了 20 秒超时，超时会杀掉并
在下次请求时重启服务。键盘写命令之间至少间隔 1.2 秒；服务端已经内置这个节流。

## 为什么先做 stdio，而不是 D-Bus

stdio 方案改动最小：不引入总线、不需要 systemd 服务、生命周期跟着 GUI 走，
一份 Rust 协议实现仍然同时服务 CLI 和 GUI。等出现托盘、热插拔、多个客户端或
Flatpak 沙箱需求时，再把同样的方法语义搬到 D-Bus，协议层不用重写。

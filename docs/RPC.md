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
```

`id` 原样返回，由客户端生成。

## 方法

| 方法 | 参数 | 说明 |
| --- | --- | --- |
| `status` / `refresh` | 无 | 读取完整状态 |
| `setDpi` | `values: [u16;6]` | 一次写六档并启用六档 |
| `setDpi` | `stage: 0-5`, `value: u16` | 写单档，不切换当前档位 |
| `setStage` | `stage: 0-5` | 切换当前 DPI 档位 |
| `setRate` | `hz: 125/500/1000/2000/4000/8000` | 设置回报率 |
| `setDebounce` | `ms: 0-30` | 按键去抖 |
| `setSleep` | `minutes: 0-60` | 休眠时间，0 = 关闭 |
| `setLod` | `mm: 0.7/1/2` | 抬起高度 |
| `setProfile` | `profile: 0-2` | 切换板载配置 |
| `backup` | `path?: string` | 备份 63 字节配置块 |
| `ping` | 无 | 连通性检查，不需要设备 |

## 响应

成功：

```json
{
  "id": 2,
  "ok": true,
  "message": "回报率 = 1000 Hz",
  "state": {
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

所有写方法成功后都会 `confirm` 回读，再返回最新的 `state`，所以 GUI 不需要额外发一次
`status`。`status` / `refresh` 会重新读 `0x11 0x06`，因此电量、充电和连接状态会更新；
其他方法复用当前会话里的 identity。GUI 客户端给每个请求设了 20 秒超时，超时会杀掉并
在下次请求时重启服务。

## 为什么先做 stdio，而不是 D-Bus

stdio 方案改动最小：不引入总线、不需要 systemd 服务、生命周期跟着 GUI 走，
一份 Rust 协议实现仍然同时服务 CLI 和 GUI。等出现托盘、热插拔、多个客户端或
Flatpak 沙箱需求时，再把同样的方法语义搬到 D-Bus，协议层不用重写。

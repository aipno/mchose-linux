# MCHOSE BLK 耳机协议（V9 PRO 实测）

> 鼠标见 [`PROTOCOL.md`](PROTOCOL.md)，键盘见 [`KEYBOARD.md`](KEYBOARD.md)。

本文记录 MCHOSE V9 PRO（USB `291d:385d`，C-Media 控制器）使用的 BLK 耳机协议。
命令表来自官方 M HUB 前端，电量、音效模式和耳机/接收器固件均已在 Linux 本机回读验证。
S9 PRO / G9 PRO / V9 / X9 等同系列耳机使用同一套 `0x55` / `0xAA` 报告。

## 1. USB 拓扑

设备是 USB 复合设备：

| 接口 | 用途 |
| --- | --- |
| 0 | 厂商 HID：`0x55` 输出/输入，`0xAA` feature，另有 `0x41` / `0xED` 集合 |
| 1 | USB Audio（扬声器） |
| 2 | USB Audio（麦克风） |
| 3 | HID（音量键等标准用途） |

配置接口通常是一个 hidraw 节点，例如 `/dev/hidraw0`。不要写死编号：按
`291d:385d`、HID name 里的 `MCHOSE`，以及 report descriptor 是否同时包含
usage page `0xFF90` + report `0x55`、usage page `0xFF22` + report `0xAA` 来匹配。

report descriptor 里的关键集合：

```
06 90 FF        usage page 0xFF90
85 55           report ID 0x55
95 3F           input  63 字节
95 3F 91 02     output 63 字节

06 22 FF        usage page 0xFF22
85 AA           report ID 0xAA
95 3F B2 02 01  feature 63 字节
```

## 2. `0x55`：电量与音效模式

这一组命令通过 hidraw 的 `write()` / `read()` 收发，不是 feature ioctl。
Linux 的 hidraw 读写缓冲区第一位都是 report ID：

```
发送: 55 <command> <args...> 补 0 到 64 字节
读取: 55 <command> <data...>
```

命令字节：

| 命令 | 请求 | 回复 | 说明 |
| --- | --- | --- | --- |
| `101` (`0x65`) | `65 01` | `65 <电量> <状态>` | 电量 0-100，状态见下 |
| `17` (`0x11`) | `11` | `11 <模式>` | 查询音效模式 |
| `33` (`0x21`) | `21 01 <模式>` | 无 | 设置音效模式 |

状态字节：

| 值 | 含义 |
| --- | --- |
| `2` | 放电中 |
| `3` | 充电中 |
| `4` | 已充满 |
| `26` | 休眠 |

音效模式：

| 值 | 含义 |
| --- | --- |
| `0` | 游戏模式 1 |
| `1` | 游戏模式 2 |
| `2` | 音乐模式 |

设置命令没有回复。写入后重新查询 `17`，读到新值才算成功；本工具会回读确认。

## 3. `0xAA`：固件版本

这一组通过 feature report 收发：

```
发送: HIDIOCSFEATURE([AA, 01, <target>, 0...])
等待: 300 ms
读取: HIDIOCGFEATURE([AA, ...])
回复: AA 01 <v0> <v1> <v2> <v3> ...
```

`target`：

| 值 | 含义 |
| --- | --- |
| `0` | 耳机固件 |
| `1` | 接收器固件 |

版本号是 4 个十进制字节直接拼接，例如 `00 00 03 06` -> `0036`。
本机 V9 PRO 实测：耳机 `0036`、接收器 `0012`。原始回复示例：

```
发送  aa 01 00
回复  aa 01 00 00 03 06 ff 25 ...
发送  aa 01 01
回复  aa 01 00 00 01 02 ...
```

## 4. 原始命令

```sh
mchose --headset raw 55 65 01      # 电量
mchose --headset raw 55 11         # 音效模式
mchose --headset raw 55 21 01 02   # 设为音乐模式
mchose --headset raw aa 01 00      # 读耳机固件
```

`raw 55` 发送 output report 后读取一条 input report；`raw aa` 发送 feature report
后读取 feature report。写未知命令前建议先记录当前值，耳机没有整块配置备份。

## 5. 未接入的部分

M HUB 里的 EQ、空间音效、麦克风降噪、魔幻音效等由 Windows C-Media 音频驱动
（APO）处理，不走这条 HID 协议，因此 Linux 用户态程序无法直接设置。耳机作为
标准 USB Audio 设备，音量和麦克风在 Linux 下由 PipeWire/ALSA 正常控制。

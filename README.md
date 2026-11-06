# mchose-linux

在 Linux 上配置迈从（MCHOSE）游戏鼠标。**用户态程序，不写内核驱动，不常驻后台。**

官方 M HUB 只有 Windows 版（网页版也只保证 macOS），Linux 下鼠标能用，但 DPI、回报率、
抬起高度、去抖、休眠这些设置都改不了。这个项目直接通过 hidraw 和鼠标的厂商 HID
接口通信，把设置写进鼠标自己的板载配置。

已在真机上验证：

| 设备 | USB（接收器） | 机体 PID | 固件 |
| --- | --- | --- | --- |
| MCHOSE K7 Ultra | `3837:1001` | `3837:4150` | `5.28.5.0` |

其他带 `0xFF01` 厂商配置接口的迈从鼠标理论上也能读，型号数据会走通用回退；
欢迎提 issue 补充实测数据。

## 功能

- QML GUI（PySide6）：电量、六档 DPI、回报率、去抖、休眠、LOD、板载配置、备份
- `info` / `show` / `status --json` / `battery`：型号、固件、连接方式、电量、当前设置
- DPI：单档修改、指定档位、一次写六档、切换当前档位
- 回报率：125 / 500 / 1000 / 2000 / 4000 / 8000 Hz
- 按键去抖、休眠时间、抬起高度（0.7 / 1 / 2 mm）、三组板载配置切换
- 配置块备份 / 恢复，原始配置自动备份
- `raw`：直接收发一帧，方便继续逆向其他字段

**暂未实现**：按键重映射、宏、灯光、固件升级。K7 Ultra 的核心性能设置已经覆盖。

## 安装

需要 Rust 和 cargo：

```sh
git clone https://git.iswxl.cn/aipno/mchose-linux.git
cd mchose-linux
./install.sh
```

`install.sh` 会：

1. `cargo build --release`
2. 把二进制装到 `~/.local/bin/mchose`
3. 安装 udev 规则（需要输入一次 sudo 密码）
4. 重新加载 udev

装完后**重新插拔接收器**，让规则生效。确保 `~/.local/bin` 在 `PATH` 里。

手动安装也可以：

```sh
cargo build --release
install -Dm755 target/release/mchose ~/.local/bin/mchose
sudo install -Dm644 70-mchose.rules /etc/udev/rules.d/70-mchose.rules
sudo udevadm control --reload-rules
sudo udevadm trigger
```

没有 udev 规则时 `/dev/hidrawN` 是 `root:root 0600`，普通用户会看到
“Permission denied”。规则同时支持 `0x5253` 和 `0x3837` 两个迈从 VID。

## GUI

<img src="docs/gui.png" width="760" alt="mchose GUI：电量、六档 DPI、回报率、去抖、休眠、LOD 和板载配置">

GUI 用 PySide6 + QML。协议仍然只由 Rust 实现：GUI 启动一个常驻的 `mchose serve`，
通过 stdin/stdout 的 JSON Lines 通信，点击按钮不会重新起进程、重新打开设备。
需要 Python 3.10+ 和 PySide6 6.5+：

```sh
# Arch
sudo pacman -S pyside6

# 或者 pip
python3 -m pip install -r gui/requirements.txt
```

先装好 CLI 和 udev 规则（如果之前装过旧版，重新运行一次 `./install.sh` 更新二进制），然后：

```sh
python3 gui/main.py
# 或者
./gui/run.sh
```

GUI 会自动在 `PATH`、`target/release/mchose`、`~/.local/bin/mchose` 里找 CLI；
也可以用 `MCHOSE_BIN=/path/to/mchose` 指定。RPC 方法、请求/响应格式见
[`docs/RPC.md`](docs/RPC.md)。

## 用法

```sh
mchose devices                 # 找配置接口，例如 /dev/hidraw2
mchose info                    # 型号、固件、电量、当前设置
mchose show                    # 六档 DPI、回报率、去抖、休眠、LOD
mchose status --json           # 机器可读状态，GUI 和脚本用这个
mchose serve                   # 常驻 stdio JSON-RPC，GUI 使用
mchose battery                 # 只输出电量，适合脚本

mchose dpi 1600                # 改当前档位
mchose dpi 800 --stage 0       # 改第 1 档，不切换
mchose dpi --list 400,800,1600,3200,6400,42000
mchose stage 2                 # 切到第 3 档
mchose rate 8000               # 8K 回报率
mchose debounce 3
mchose sleep 5                 # 5 分钟无操作休眠；0 关闭
mchose lod 1                   # 1 mm
mchose profile 1               # 第 2 组板载配置

mchose backup mouse.bin
mchose restore mouse.bin
mchose raw 11 06               # 原始读命令，打印解码后的回复
```

`--device /dev/hidrawN` 可以跳过自动探测。

### 安全

- 第一次写操作前，原始 63 字节配置会保存到
  `~/.local/state/mchose/config.original.bin`，只保存一次。
- 大部分写命令写完会回读校验；失败会报错，不会静默成功。
- 不碰固件，不会刷砖。
- `raw` 是裸写接口，写未知命令前请先 `backup`。
- GUI 打开时会保持一个 `mchose serve` 进程；不要同时用 CLI 改同一项设置，
  两边不会自动同步，最后一次写入为准。

## 它是怎么工作的

鼠标的第三个 USB 接口是一个厂商 HID 集合（usage page `0xFF01`），用两个 feature report：

| Report | 长度 | 用途 |
| --- | --- | --- |
| `0x11` | 20 字节 | 短命令：设备信息、回报率、DPI 档位、去抖、休眠、LOD、配置切换 |
| `0x12` | 64 字节 | 长命令：完整 63 字节配置块、按键、宏 |

负载在总线上逐字节 `XOR 0xFF`，没有校验和；回复用 report ID 和命令回显匹配。
详细帧格式、实测样本和 K7 Ultra 的差异见 [`docs/PROTOCOL.md`](docs/PROTOCOL.md)。

GUI 不再每次起进程：它保持一个 `mchose serve`，通过 stdin/stdout 的 JSON Lines 调用
同一组 Rust 函数。RPC 方法和字段见 [`docs/RPC.md`](docs/RPC.md)。

几个实现上的坑：

- 鼠标空闲后的第一条请求经常返回全零，必须重发，不能当成“配置被清空”。
- 连续命令太快会让配置通道卡住，帧之间至少间隔 25 ms。
- K7 Ultra 的回报率写在配置块 `byte[2]` 高半字节，设备主动推送里的回报率字段也跟着它；
  `byte[1]` 的高半字节不会同步。
- K7 Ultra 的 LOD 索引可直接从配置块 `sensor` 低 2 位读回，
  0/1/2 分别对应 0.7/1/2 mm。

## 协议来源与致谢

协议是从官方 M HUB 的 WebHID 前端和真机实验中还原的。以下项目的公开文档/实现
提供了重要交叉验证（均为 MIT）：

- [alexfrih/mchose-linux](https://github.com/alexfrih/mchose-linux) — 帧格式、命令表、配置块字段
- [LORQAQ/mchose-tray](https://github.com/LORQAQ/mchose-tray) — K7 Ultra 型号数据、半字节实验
- [Brokeos/mchose-lite](https://github.com/Brokeos/mchose-lite) — 同一套 feature report 协议

本项目是独立实现，没有复制上述项目的代码；协议常量来自公开文档和本机实测。

MCHOSE、M HUB 等名称属于其权利人。本项目与迈从官方无关。

## License

MIT，见 [LICENSE](LICENSE)。

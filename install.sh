#!/bin/sh
set -eu
cd "$(dirname "$0")"

cargo build --release

install -Dm755 target/release/mchose "${HOME}/.local/bin/mchose"
sudo install -Dm644 70-mchose.rules /etc/udev/rules.d/70-mchose.rules
sudo udevadm control --reload-rules
sudo udevadm trigger

printf '\n已安装: %s/.local/bin/mchose\n' "$HOME"
printf '请重新插拔接收器，然后运行: mchose info\n'
if python3 -c 'import PySide6' >/dev/null 2>&1; then
    printf 'GUI: python3 gui/main.py\n'
else
    printf '提示: 未检测到 PySide6，GUI 不可用；安装后运行 python3 gui/main.py\n'
fi

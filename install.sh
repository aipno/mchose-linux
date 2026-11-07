#!/bin/sh
set -eu
cd "$(dirname "$0")"

if command -v pacman >/dev/null 2>&1 && pacman -Q mchose >/dev/null 2>&1; then
    printf '检测到已通过 pacman 安装的 mchose；请用打包脚本更新，不要运行 install.sh。\n'
    printf '  ./packaging/arch/build.sh && sudo pacman -U mchose-*.pkg.tar.zst\n'
    exit 0
fi

cargo build --release

install -Dm755 target/release/mchose "${HOME}/.local/bin/mchose"
sudo install -Dm644 70-mchose.rules /etc/udev/rules.d/70-mchose.rules
sudo udevadm control --reload-rules
sudo udevadm trigger

printf '\n已安装: %s/.local/bin/mchose\n' "$HOME"
printf '请重新插拔接收器/键盘/耳机，然后运行: mchose info、mchose --keyboard info 或 mchose --headset info\n'
if python3 -c 'import PySide6' >/dev/null 2>&1; then
    printf 'GUI: python3 gui/main.py\n'
else
    printf '提示: 未检测到 PySide6，GUI 不可用；安装后运行 python3 gui/main.py\n'
fi

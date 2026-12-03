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
if command -v cmake >/dev/null 2>&1 \
    && cmake -S gui -B gui/build -DCMAKE_BUILD_TYPE=Release >/dev/null; then
    cmake --build gui/build --parallel
    install -Dm755 gui/build/mchose-gui "${HOME}/.local/bin/mchose-gui"
    printf 'GUI: %s/.local/bin/mchose-gui\n' "$HOME"
else
    printf '提示: 未检测到 Qt 6 开发包或 cmake，GUI 未安装；安装 qt6-base qt6-declarative qt6-svg cmake 后重新运行 ./install.sh\n'
fi

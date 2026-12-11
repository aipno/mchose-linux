# mchose-linux 开发与发布命令。
#
# 运行 `make help` 查看所有目标。

CARGO ?= cargo
CMAKE ?= cmake
SUDO ?= sudo
PREFIX ?= $(HOME)/.local
GUI_BUILD ?= gui/build
ARGS ?=

.DEFAULT_GOAL := build

.PHONY: all build debug test fmt fmt-check lint check gui run run-cli install udev package clean help

all: build gui ## 构建 CLI 和 GUI

build: ## 构建 CLI（release）
	$(CARGO) build --release

debug: ## 构建 CLI（debug）
	$(CARGO) build

test: ## 运行 Rust 单元测试
	$(CARGO) test

fmt: ## 格式化 Rust 代码
	$(CARGO) fmt

fmt-check: ## 检查 Rust 代码格式（不修改文件）
	$(CARGO) fmt --check

lint: ## 运行 clippy（警告视为错误）
	$(CARGO) clippy --all-targets -- -D warnings

check: fmt-check lint test ## 依次检查格式、clippy 并运行测试

gui: ## 构建 Qt/QML GUI
	$(CMAKE) -S gui -B $(GUI_BUILD) -DCMAKE_BUILD_TYPE=Release
	$(CMAKE) --build $(GUI_BUILD) --parallel

run: build gui ## 构建并启动 GUI（ARGS 原样传给程序）
	./$(GUI_BUILD)/mchose-gui $(ARGS)

run-cli: build ## 构建并运行 CLI（ARGS 例如 "status --json"）
	./target/release/mchose $(ARGS)

install: ## 安装 CLI、GUI 和 udev 规则到 ~/.local（需要 sudo）
	./install.sh

udev: ## 只安装 udev 规则并重新加载
	$(SUDO) install -Dm644 70-mchose.rules /etc/udev/rules.d/70-mchose.rules
	$(SUDO) udevadm control --reload-rules
	$(SUDO) udevadm trigger

package: ## 构建 Arch 包（需要 makepkg）
	./packaging/arch/build.sh

clean: ## 删除 Rust 与 GUI 构建产物
	$(CARGO) clean
	rm -rf $(GUI_BUILD)

help: ## 显示本帮助
	@awk 'BEGIN {FS = ":.*## "} /^[a-zA-Z0-9_-]+:.*## / {printf "  make %-10s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

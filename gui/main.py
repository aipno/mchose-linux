#!/usr/bin/env python3
"""PySide6/QML frontend for MCHOSE mice.

The Rust binary owns the HID protocol. The GUI keeps one `mchose serve`
process alive and talks JSON Lines over stdin/stdout, so a click does not pay
for process startup and device re-open every time.
"""

from __future__ import annotations

import json
import os
import shutil
import sys
import time
from pathlib import Path

from PySide6.QtCore import Property, QObject, QProcess, QSize, QTimer, QUrl, Signal, Slot
from PySide6.QtGui import QGuiApplication
from PySide6.QtQuick import QQuickView

SLEEP_VALUES = [0, 1, 3, 5, 10, 30, 60]
SLEEP_LABELS = ["关闭", "1 分钟", "3 分钟", "5 分钟", "10 分钟", "30 分钟", "60 分钟"]
PROFILE_LABELS = ["配置 1", "配置 2", "配置 3"]


def find_binary() -> str | None:
    override = os.environ.get("MCHOSE_BIN")
    if override and Path(override).exists():
        return override
    found = shutil.which("mchose")
    if found:
        return found
    root = Path(__file__).resolve().parent.parent
    for candidate in (root / "target/release/mchose", Path.home() / ".local/bin/mchose"):
        if candidate.exists():
            return str(candidate)
    return None


class Backend(QObject):
    dataChanged = Signal()
    dpiChanged = Signal()
    busyChanged = Signal()
    messageChanged = Signal()

    def __init__(self) -> None:
        super().__init__()
        self._bin = find_binary()
        self._proc = QProcess(self)
        self._proc.readyReadStandardOutput.connect(self._on_stdout)
        self._proc.readyReadStandardError.connect(self._on_stderr)
        self._proc.finished.connect(self._on_finished)
        self._proc.errorOccurred.connect(self._on_process_error)

        self._timeout = QTimer(self)
        self._timeout.setSingleShot(True)
        self._timeout.setInterval(20000)
        self._timeout.timeout.connect(self._on_timeout)
        self._timed_out = False

        self._stdout_buffer = b""
        self._request_id = 0
        self._pending: int | None = None
        self._busy = False
        self._message = ""
        self._error = ""
        self._state: dict = {}
        self._dpi = [400, 800, 1600, 3200, 6400, 42000]
        self._active_stage = 0
        self._rate_index = 0
        self._debounce = 8
        self._sleep_index = 0
        self._lod_index = 0
        self._profile_index = 0

        if not self._bin:
            self._error = (
                "找不到 mchose 可执行文件。请先运行 ./install.sh，"
                "或设置 MCHOSE_BIN 指向 target/release/mchose。"
            )

    # ------------------------------------------------------------- read-only

    def _available(self) -> bool:
        return bool(self._state)

    def _name(self) -> str:
        return self._state.get("name", "未连接")

    def _firmware(self) -> str:
        return self._state.get("firmware", "")

    def _connection(self) -> str:
        return self._state.get("connection", "")

    def _device_path(self) -> str:
        return self._state.get("device", "")

    def _battery(self) -> int:
        return int(self._state.get("battery", 0))

    def _charging(self) -> bool:
        return bool(self._state.get("charging", False))

    def _connected(self) -> bool:
        return bool(self._state.get("connected", False))

    def _dpi_values(self) -> list[int]:
        return list(self._dpi)

    def _dpi_max(self) -> int:
        return int(self._state.get("dpi_max", 42000))

    def _enabled_stages(self) -> int:
        return int(self._state.get("enabled_stages", 6))

    def _rate_options(self) -> list[str]:
        return [f"{hz} Hz" for hz in self._state.get("rates", [])]

    def _lod_options(self) -> list[str]:
        return [lod.get("label", "?") for lod in self._state.get("lods", [])]

    def _sleep_options(self) -> list[str]:
        return list(SLEEP_LABELS)

    def _profile_options(self) -> list[str]:
        return list(PROFILE_LABELS)

    # --------------------------------------------------------------- setters

    def _set_active_stage(self, value: int) -> None:
        value = max(0, min(5, int(value)))
        if value != self._active_stage:
            self._active_stage = value
            self.dataChanged.emit()

    def _set_rate_index(self, value: int) -> None:
        value = int(value)
        rates = self._state.get("rates", [])
        if 0 <= value < len(rates) and value != self._rate_index:
            self._rate_index = value
            self.dataChanged.emit()

    def _set_debounce(self, value: int) -> None:
        value = max(0, min(30, int(value)))
        if value != self._debounce:
            self._debounce = value
            self.dataChanged.emit()

    def _set_sleep_index(self, value: int) -> None:
        value = int(value)
        if 0 <= value < len(SLEEP_VALUES) and value != self._sleep_index:
            self._sleep_index = value
            self.dataChanged.emit()

    def _set_lod_index(self, value: int) -> None:
        value = int(value)
        lods = self._state.get("lods", [])
        if 0 <= value < len(lods) and value != self._lod_index:
            self._lod_index = value
            self.dataChanged.emit()

    def _set_profile_index(self, value: int) -> None:
        value = int(value)
        if 0 <= value < 3 and value != self._profile_index:
            self._profile_index = value
            self.dataChanged.emit()

    # ------------------------------------------------------------- properties

    deviceAvailable = Property(bool, _available, notify=dataChanged)
    name = Property(str, _name, notify=dataChanged)
    firmware = Property(str, _firmware, notify=dataChanged)
    connection = Property(str, _connection, notify=dataChanged)
    devicePath = Property(str, _device_path, notify=dataChanged)
    battery = Property(int, _battery, notify=dataChanged)
    charging = Property(bool, _charging, notify=dataChanged)
    connected = Property(bool, _connected, notify=dataChanged)
    dpiValues = Property("QVariantList", _dpi_values, notify=dpiChanged)
    dpiMax = Property(int, _dpi_max, notify=dataChanged)
    enabledStages = Property(int, _enabled_stages, notify=dataChanged)
    rateOptions = Property("QVariantList", _rate_options, notify=dataChanged)
    sleepOptions = Property("QVariantList", _sleep_options, notify=dataChanged)
    lodOptions = Property("QVariantList", _lod_options, notify=dataChanged)
    profileOptions = Property("QVariantList", _profile_options, notify=dataChanged)

    activeStage = Property(
        int, lambda self: self._active_stage, _set_active_stage, notify=dataChanged
    )
    rateIndex = Property(
        int, lambda self: self._rate_index, _set_rate_index, notify=dataChanged
    )
    debounceMs = Property(
        int, lambda self: self._debounce, _set_debounce, notify=dataChanged
    )
    sleepIndex = Property(
        int, lambda self: self._sleep_index, _set_sleep_index, notify=dataChanged
    )
    lodIndex = Property(
        int, lambda self: self._lod_index, _set_lod_index, notify=dataChanged
    )
    profileIndex = Property(
        int, lambda self: self._profile_index, _set_profile_index, notify=dataChanged
    )

    busy = Property(bool, lambda self: self._busy, notify=busyChanged)
    statusMessage = Property(str, lambda self: self._message, notify=messageChanged)
    errorMessage = Property(str, lambda self: self._error, notify=messageChanged)

    # --------------------------------------------------------------- responses

    def _set_busy(self, busy: bool) -> None:
        if busy != self._busy:
            self._busy = busy
            self.busyChanged.emit()

    def _set_message(self, text: str) -> None:
        self._message = text
        self._error = ""
        self.messageChanged.emit()

    def _set_error(self, text: str) -> None:
        self._error = text
        self._message = ""
        self.messageChanged.emit()

    def _apply_state(self, data: dict) -> None:
        self._state = data
        dpi = [int(v) for v in data.get("dpi", [])][:6]
        while len(dpi) < 6:
            dpi.append(0)
        self._dpi = dpi
        self._active_stage = int(data.get("active_stage", 0))

        rates = data.get("rates", [])
        rate_hz = data.get("rate_hz")
        try:
            self._rate_index = rates.index(rate_hz)
        except ValueError:
            self._rate_index = int(data.get("rate_index", 0))

        self._debounce = int(data.get("debounce_ms", 0))
        sleep = int(data.get("sleep_minutes", 0))
        self._sleep_index = SLEEP_VALUES.index(sleep) if sleep in SLEEP_VALUES else 0

        lod_index = data.get("lod_index")
        lods = data.get("lods", [])
        self._lod_index = next(
            (i for i, lod in enumerate(lods) if lod.get("index") == lod_index), 0
        )
        self._profile_index = int(data.get("profile", 0))

        self.dpiChanged.emit()
        self.dataChanged.emit()

    # --------------------------------------------------------------- transport

    def _ensure_server(self) -> bool:
        if self._proc.state() != QProcess.NotRunning:
            return True
        if not self._bin:
            self._set_error(self._error or "找不到 mchose 可执行文件")
            return False
        self._proc.start(self._bin, ["serve"])
        if not self._proc.waitForStarted(3000):
            self._set_error(f"无法启动 mchose serve: {self._proc.errorString()}")
            return False
        return True

    def _send(self, method: str, params: dict | None = None) -> None:
        if self._busy:
            return
        if not self._ensure_server():
            return

        self._request_id += 1
        request = {"id": self._request_id, "method": method}
        if params:
            request.update(params)
        self._pending = self._request_id
        self._set_busy(True)
        self._timeout.start()

        payload = (json.dumps(request, ensure_ascii=False) + "\n").encode("utf-8")
        if self._proc.write(payload) < 0:
            self._timeout.stop()
            self._pending = None
            self._set_busy(False)
            self._set_error("发送请求失败: " + self._proc.errorString())

    def _on_stdout(self) -> None:
        self._stdout_buffer += bytes(self._proc.readAllStandardOutput())
        while b"\n" in self._stdout_buffer:
            line, self._stdout_buffer = self._stdout_buffer.split(b"\n", 1)
            if line.strip():
                self._handle_response(line)

    def _handle_response(self, line: bytes) -> None:
        try:
            response = json.loads(line.decode("utf-8", "replace"))
        except Exception as exc:  # noqa: BLE001 - surface malformed output
            self._timeout.stop()
            self._pending = None
            self._set_busy(False)
            self._set_error(f"RPC 回复不是 JSON: {exc}\n{line[:200]!r}")
            return

        if self._pending is None or response.get("id") != self._pending:
            return

        self._timeout.stop()
        self._pending = None
        self._set_busy(False)

        if not response.get("ok"):
            self._set_error(response.get("error", "未知 RPC 错误"))
            return

        state = response.get("state")
        if isinstance(state, dict):
            self._apply_state(state)
        self._set_message(response.get("message") or "完成")

    def _on_stderr(self) -> None:
        data = bytes(self._proc.readAllStandardError()).decode("utf-8", "replace").strip()
        if data:
            print(data, file=sys.stderr)

    def _on_timeout(self) -> None:
        if self._pending is None:
            return
        self._timed_out = True
        self._pending = None
        self._set_busy(False)
        self._set_error("mchose serve 超时，已停止服务；下次请求会重启")
        self._proc.kill()
        self._proc.waitForFinished(1000)

    def _on_finished(self, exit_code: int, _exit_status) -> None:
        self._timeout.stop()
        self._pending = None
        self._stdout_buffer = b""
        self._set_busy(False)
        if self._timed_out:
            self._timed_out = False
            return
        if exit_code != 0:
            self._set_error(f"mchose serve 已退出（退出码 {exit_code}）")
        else:
            self._set_error("mchose serve 已退出")

    def _on_process_error(self, error) -> None:
        self._timeout.stop()
        self._pending = None
        self._stdout_buffer = b""
        self._set_busy(False)
        self._set_error(f"mchose serve 无法启动: {error}")

    def shutdown(self) -> None:
        """Close serve before the QML engine and this QObject go away."""
        self._timeout.stop()
        if self._proc.state() == QProcess.NotRunning:
            return
        self._proc.closeWriteChannel()
        if not self._proc.waitForFinished(5000):
            self._proc.terminate()
            if not self._proc.waitForFinished(1000):
                self._proc.kill()
                self._proc.waitForFinished(1000)

    # --------------------------------------------------------------- commands

    @Slot()
    def refresh(self) -> None:
        self._send("status")

    @Slot("QVariantList")
    def applyDpi(self, values) -> None:
        dpi = [int(v) for v in values]
        if len(dpi) != 6:
            self._set_error("需要六个 DPI 值")
            return
        self._send("setDpi", {"values": dpi})

    @Slot()
    def applyStage(self) -> None:
        self._send("setStage", {"stage": self._active_stage})

    @Slot()
    def applyRate(self) -> None:
        rates = self._state.get("rates", [])
        if not rates:
            self._set_error("还没有读到设备")
            return
        self._send("setRate", {"hz": rates[self._rate_index]})

    @Slot()
    def applyDebounce(self) -> None:
        self._send("setDebounce", {"ms": self._debounce})

    @Slot()
    def applySleep(self) -> None:
        self._send("setSleep", {"minutes": SLEEP_VALUES[self._sleep_index]})

    @Slot()
    def applyLod(self) -> None:
        lods = self._state.get("lods", [])
        if not lods:
            self._set_error("还没有读到设备")
            return
        lod = lods[self._lod_index]
        self._send("setLod", {"mm": lod.get("mm", 1)})

    @Slot()
    def applyProfile(self) -> None:
        self._send("setProfile", {"profile": self._profile_index})

    @Slot()
    def backup(self) -> None:
        base = os.environ.get("XDG_STATE_HOME")
        path = (
            Path(base) if base else Path.home() / ".local/state"
        ) / "mchose" / f"gui-backup-{int(time.time())}.bin"
        path.parent.mkdir(parents=True, exist_ok=True)
        self._send("backup", {"path": str(path)})


def main() -> int:
    os.environ.setdefault("QT_QUICK_CONTROLS_STYLE", "Basic")
    app = QGuiApplication(sys.argv)
    app.setApplicationName("MCHOSE")
    app.setOrganizationName("mchose-linux")

    view = QQuickView()
    backend = Backend()
    app._backend = backend  # keep alive while the QML scene tears down
    app.aboutToQuit.connect(backend.shutdown)
    view.rootContext().setContextProperty("backend", backend)
    view.setSource(QUrl.fromLocalFile(str(Path(__file__).resolve().parent / "Main.qml")))

    if view.status() == QQuickView.Error:
        for error in view.errors():
            print(error.toString(), file=sys.stderr)
        return 1

    view.setTitle("MCHOSE")
    view.setResizeMode(QQuickView.SizeRootObjectToView)
    view.resize(980, 820)
    view.setMinimumSize(QSize(760, 600))
    view.show()

    try:
        backend.refresh()
        return app.exec()
    finally:
        view.setSource(QUrl())
        backend.shutdown()


if __name__ == "__main__":
    raise SystemExit(main())

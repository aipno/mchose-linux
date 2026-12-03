import QtQuick
import QtQuick.Layouts

PageScrollView {
    id: page

    GlassCard {
        Layout.fillWidth: true
        title: "设备信息"
        subtitle: "数据直接从设备的厂商 HID 接口读取。"

        InfoRow { label: "名称"; value: backend.deviceAvailable ? backend.name : "未连接" }
        Rectangle { Layout.fillWidth: true; Layout.preferredHeight: 1; color: Theme.hairline }
        InfoRow { label: "类型"; value: backend.kindLabel }
        Rectangle { Layout.fillWidth: true; Layout.preferredHeight: 1; color: Theme.hairline }
        InfoRow {
            label: "固件"
            value: backend.firmware.length > 0 ? backend.firmware : "—"
        }
        Rectangle { Layout.fillWidth: true; Layout.preferredHeight: 1; color: Theme.hairline }
        InfoRow {
            label: "连接"
            value: backend.connection.length > 0 ? backend.connection : "—"
        }
        Rectangle { Layout.fillWidth: true; Layout.preferredHeight: 1; color: Theme.hairline }
        InfoRow {
            label: "电量"
            value: backend.deviceAvailable
                   ? backend.battery + "%" + (backend.chargeStatus.length > 0
                                              ? " · " + backend.chargeStatus : "")
                   : "—"
        }
        Rectangle { Layout.fillWidth: true; Layout.preferredHeight: 1; color: Theme.hairline }
        InfoRow {
            label: "设备路径"
            value: backend.devicePath.length > 0 ? backend.devicePath : "—"
        }
    }

    GlassCard {
        Layout.fillWidth: true
        visible: !backend.isHeadset
        title: "备份配置"
        subtitle: "备份文件默认保存到 ~/.local/state/mchose。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 12

            Text {
                Layout.fillWidth: true
                text: backend.isKeyboard
                      ? "键盘备份为 JSON，包含灯光、性能和三层按键映射。写入设置前也会自动备份。"
                      : "鼠标备份为设备原始配置块（.bin）。写入设置前也会自动备份。"
                color: Theme.textSecondary
                font.family: Theme.fontFamily
                font.pixelSize: 11
                wrapMode: Text.Wrap
            }

            AppButton {
                text: "备份当前配置"
                variant: "secondary"
                icon: "download"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.backup()
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        title: "运行状态"
        subtitle: "GUI 通过常驻的 mchose serve 读写设备，命令不会每次重启进程。"

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: 54
            radius: 12
            color: backend.errorMessage.length > 0
                   ? Qt.rgba(0.92, 0.29, 0.24, 0.10)
                   : Qt.rgba(1, 1, 1, 0.26)
            border.width: 1
            border.color: backend.errorMessage.length > 0
                            ? Qt.rgba(0.92, 0.29, 0.24, 0.22)
                            : Qt.rgba(1, 1, 1, 0.42)

            RowLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 9

                Rectangle {
                    width: 7
                    height: 7
                    radius: 3.5
                    color: backend.errorMessage.length > 0 ? Theme.danger
                           : (backend.busy ? Theme.warning : Theme.success)
                }

                Text {
                    Layout.fillWidth: true
                    text: backend.errorMessage.length > 0
                          ? backend.errorMessage
                          : (backend.statusMessage.length > 0
                             ? backend.statusMessage
                             : (backend.deviceAvailable ? "就绪" : "未读取到设备"))
                    color: backend.errorMessage.length > 0 ? Theme.danger : Theme.textSecondary
                    font.family: Theme.fontFamily
                    font.pixelSize: 11
                    wrapMode: Text.Wrap
                }

                AppButton {
                    text: "刷新"
                    variant: "secondary"
                    small: true
                    icon: "refresh"
                    enabled: !backend.busy
                    onClicked: backend.refresh()
                }
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        title: "关于"
        subtitle: "mchose-linux 是面向 Linux 的用户态配置工具。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            Image {
                Layout.preferredWidth: 44
                Layout.preferredHeight: 44
                source: Theme.icon("app-icon")
                sourceSize.width: 128
                sourceSize.height: 128
                smooth: true
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 3

                Text {
                    text: "MCHOSE HUB for Linux"
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 14
                    font.weight: Font.DemiBold
                }

                Text {
                    Layout.fillWidth: true
                    text: "版本 " + Qt.application.version + " · 不写内核驱动 · 不常驻后台"
                    color: Theme.textTertiary
                    font.family: Theme.fontFamily
                    font.pixelSize: 10
                }
            }

            Text {
                text: "github.com/aipno/mchose-linux"
                color: Theme.accentBlue
                font.family: Theme.fontFamily
                font.pixelSize: 11
                font.weight: Font.Medium
                font.underline: linkHover.hovered

                HoverHandler {
                    id: linkHover
                    cursorShape: Qt.PointingHandCursor
                }

                TapHandler {
                    onTapped: Qt.openUrlExternally("https://github.com/aipno/mchose-linux")
                }
            }
        }
    }
}

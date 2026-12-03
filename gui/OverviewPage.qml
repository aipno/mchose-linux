import QtQuick
import QtQuick.Layouts

PageScrollView {
    id: page

    signal pageRequested(int index)

    readonly property color heroAccent: backend.kind === "keyboard"
                                       ? (Theme.isHexColor(backend.lightColor)
                                          ? backend.lightColor : Theme.accentBlue)
                                       : (backend.kind === "mouse"
                                          ? Theme.stageColors[Math.max(0, Math.min(5, backend.activeStage))]
                                          : Theme.accentBlue)

    function dpiValue() {
        const values = backend.dpiValues;
        return (backend.activeStage >= 0 && backend.activeStage < values.length)
                ? String(values[backend.activeStage]) : "—";
    }

    function quickItems() {
        if (backend.kind === "mouse") {
            return [
                { page: 1, title: "DPI 档位", description: "六档灵敏度", icon: "dpi" },
                { page: 2, title: "性能", description: "回报率与去抖", icon: "performance" },
                { page: 3, title: "板载配置", description: "三组内置配置", icon: "profiles" },
                { page: 8, title: "设备信息", description: "固件与连接", icon: "device" }
            ];
        }
        if (backend.kind === "keyboard") {
            return [
                { page: 4, title: "灯光", description: "灯效与颜色", icon: "light" },
                { page: 5, title: "改键", description: "三层按键映射", icon: "keys" },
                { page: 6, title: "逐键 RGB", description: "逐键调色", icon: "palette" },
                { page: 2, title: "性能", description: "回报率与延迟", icon: "performance" }
            ];
        }
        if (backend.kind === "headset") {
            return [
                { page: 7, title: "音效模式", description: "游戏与音乐", icon: "audio" },
                { page: 8, title: "设备信息", description: "固件与电量", icon: "device" }
            ];
        }
        return [];
    }

    function primaryActionText() {
        if (backend.kind === "keyboard")
            return "调整灯效";
        if (backend.kind === "headset")
            return "切换音效模式";
        return "调整 DPI";
    }

    function primaryActionPage() {
        if (backend.kind === "keyboard")
            return 4;
        if (backend.kind === "headset")
            return 7;
        return 1;
    }

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: backend.deviceAvailable ? 216 : 198
        radius: 22
        clip: true
        color: Theme.surface
        border.width: 1
        border.color: Theme.surfaceBorder

        gradient: Gradient {
            GradientStop { position: 0.0; color: Qt.rgba(1, 1, 1, 0.58) }
            GradientStop { position: 1.0; color: Qt.rgba(1, 1, 1, 0.20) }
        }

        Rectangle {
            width: 300
            height: 300
            radius: 150
            anchors.right: parent.right
            anchors.rightMargin: 70
            anchors.verticalCenter: parent.verticalCenter
            color: page.heroAccent
            opacity: 0.10
        }

        Rectangle {
            width: 250
            height: 250
            radius: 125
            anchors.right: parent.right
            anchors.rightMargin: 100
            anchors.verticalCenter: parent.verticalCenter
            color: "transparent"
            border.width: 1
            border.color: Qt.rgba(1, 1, 1, 0.62)
        }

        Rectangle {
            width: 330
            height: 330
            radius: 165
            anchors.right: parent.right
            anchors.rightMargin: 60
            anchors.verticalCenter: parent.verticalCenter
            color: "transparent"
            border.width: 1
            border.color: Qt.rgba(1, 1, 1, 0.3)
        }

        RowLayout {
            anchors.fill: parent
            anchors.margins: 28
            spacing: 18

            ColumnLayout {
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignVCenter
                spacing: 9

                Rectangle {
                    implicitWidth: statusRow.implicitWidth + 24
                    implicitHeight: 28
                    radius: 14
                    color: Qt.rgba(1, 1, 1, 0.45)
                    border.width: 1
                    border.color: Qt.rgba(1, 1, 1, 0.65)

                    RowLayout {
                        id: statusRow
                        anchors.centerIn: parent
                        spacing: 7

                        Rectangle {
                            width: 6
                            height: 6
                            radius: 3
                            color: backend.deviceAvailable ? Theme.success : Theme.textTertiary
                        }

                        Text {
                            text: backend.deviceAvailable ? "已连接" : "等待设备"
                            color: Theme.textPrimary
                            font.family: Theme.fontFamily
                            font.pixelSize: 11
                            font.weight: Font.DemiBold
                        }

                        Rectangle {
                            visible: backend.connection.length > 0
                            width: 1
                            height: 10
                            color: Qt.rgba(0, 0, 0, 0.12)
                        }

                        Text {
                            visible: backend.connection.length > 0
                            text: backend.connection
                            color: Theme.textSecondary
                            font.family: Theme.fontFamily
                            font.pixelSize: 11
                        }
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: backend.deviceAvailable ? backend.name : "没有找到设备"
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 30
                    font.weight: Font.DemiBold
                    elide: Text.ElideRight
                }

                Text {
                    Layout.fillWidth: true
                    text: backend.deviceAvailable
                          ? (backend.kind === "mouse" ? "六档 DPI、回报率与板载配置"
                             : (backend.kind === "keyboard" ? "灯效、改键与性能设置"
                                                            : "音效模式与设备状态"))
                          : "插入接收器或键盘，然后点击刷新"
                    color: Theme.textSecondary
                    font.family: Theme.fontFamily
                    font.pixelSize: 12
                }

                RowLayout {
                    Layout.fillWidth: true
                    visible: backend.deviceAvailable
                    spacing: 9

                    Text {
                        text: "电量"
                        color: Theme.textTertiary
                        font.family: Theme.fontFamily
                        font.pixelSize: 10
                    }

                    Rectangle {
                        Layout.preferredWidth: 150
                        Layout.preferredHeight: 6
                        radius: 3
                        color: Theme.track

                        Rectangle {
                            width: parent.width * Math.max(0, Math.min(100, backend.battery)) / 100
                            height: parent.height
                            radius: 3
                            color: Theme.batteryColor(backend.battery)
                        }
                    }

                    Text {
                        text: backend.battery + "%"
                        color: Theme.textPrimary
                        font.family: Theme.fontFamily
                        font.pixelSize: 11
                        font.weight: Font.DemiBold
                    }

                    Text {
                        visible: backend.chargeStatus.length > 0
                        text: "· " + backend.chargeStatus
                        color: Theme.textTertiary
                        font.family: Theme.fontFamily
                        font.pixelSize: 10
                    }
                }

                RowLayout {
                    Layout.topMargin: 3
                    spacing: 8

                    AppButton {
                        visible: backend.deviceAvailable
                        text: page.primaryActionText()
                        variant: "primary"
                        onClicked: page.pageRequested(page.primaryActionPage())
                    }

                    AppButton {
                        text: backend.deviceAvailable ? "刷新状态" : "重新扫描"
                        variant: "secondary"
                        icon: "refresh"
                        onClicked: backend.refresh()
                    }
                }
            }

            Item {
                Layout.preferredWidth: 168
                Layout.fillHeight: true

                DeviceGlyph {
                    anchors.centerIn: parent
                    width: 150
                    height: 150
                    kind: backend.kind
                    opacity: backend.deviceAvailable ? 0.9 : 0.3
                }
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: 12
        visible: backend.deviceAvailable

        StatCard {
            Layout.fillWidth: true
            visible: backend.kind === "mouse"
            label: "当前 DPI"
            value: page.dpiValue()
            hint: "第 " + (backend.activeStage + 1) + " 档 · 共 " + backend.enabledStages + " 档"
            accentColor: Theme.stageColors[Math.max(0, Math.min(5, backend.activeStage))]
        }

        StatCard {
            Layout.fillWidth: true
            visible: backend.kind === "mouse"
            label: "回报率"
            value: (backend.rateIndex >= 0 && backend.rateIndex < backend.rateOptions.length)
                   ? backend.rateOptions[backend.rateIndex] : "—"
            hint: "轮询频率"
        }

        StatCard {
            Layout.fillWidth: true
            visible: backend.kind === "mouse"
            label: "板载配置"
            value: (backend.profileIndex >= 0 && backend.profileIndex < backend.profileOptions.length)
                   ? backend.profileOptions[backend.profileIndex] : "—"
            hint: "设备内置三组配置"
        }

        StatCard {
            Layout.fillWidth: true
            visible: backend.kind === "keyboard"
            label: "当前灯效"
            value: backend.lightModeName.length > 0 ? backend.lightModeName : "—"
            hint: "亮度 " + backend.brightness + "% · 速度 " + (backend.lightSpeed + 1)
            accentColor: Theme.textPrimary
        }

        StatCard {
            Layout.fillWidth: true
            visible: backend.kind === "keyboard"
            label: "回报率"
            value: (backend.rateIndex >= 0 && backend.rateIndex < backend.rateOptions.length)
                   ? backend.rateOptions[backend.rateIndex] : "—"
            hint: backend.latencyIndex === 1 ? "速度模式" : "标准模式"
        }

        StatCard {
            Layout.fillWidth: true
            visible: backend.kind === "keyboard"
            label: "电量"
            value: backend.battery + "%"
            hint: backend.chargeStatus.length > 0 ? backend.chargeStatus : "电池状态"
        }

        StatCard {
            Layout.fillWidth: true
            visible: backend.kind === "headset"
            label: "音效模式"
            value: (backend.audioMode >= 0 && backend.audioMode < backend.audioOptions.length)
                   ? backend.audioOptions[backend.audioMode] : "—"
            hint: "保存在耳机内部"
            accentColor: Theme.accentBlue
        }

        StatCard {
            Layout.fillWidth: true
            visible: backend.kind === "headset"
            label: "电量"
            value: backend.battery + "%"
            hint: backend.chargeStatus.length > 0 ? backend.chargeStatus : "电池状态"
        }

        StatCard {
            Layout.fillWidth: true
            visible: backend.kind === "headset"
            label: "连接"
            value: backend.connection.length > 0 ? backend.connection : "—"
            hint: backend.firmware.length > 0 ? backend.firmware : "2.4 GHz 无线"
        }
    }

    GlassCard {
        Layout.fillWidth: true
        visible: backend.deviceAvailable
        title: "快捷设置"
        subtitle: "直接跳到常用配置页"

        GridLayout {
            Layout.fillWidth: true
            columns: width > 760 ? 4 : 2
            columnSpacing: 12
            rowSpacing: 12

            Repeater {
                model: page.quickItems()

                QuickTile {
                    Layout.fillWidth: true
                    title: modelData.title
                    description: modelData.description
                    icon: modelData.icon
                    onClicked: page.pageRequested(modelData.page)
                }
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        visible: !backend.deviceAvailable
        title: "未检测到设备"
        subtitle: "设备能用但读不到设置时，通常是 udev 规则尚未生效。"

        Text {
            Layout.fillWidth: true
            text: "确认接收器、键盘或耳机已插好，并已安装 70-mchose.rules。首次安装规则后需要重新插拔设备。"
            color: Theme.textSecondary
            font.family: Theme.fontFamily
            font.pixelSize: 12
            lineHeight: 1.5
            wrapMode: Text.Wrap
        }

    }
}

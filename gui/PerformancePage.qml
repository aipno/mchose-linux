import QtQuick
import QtQuick.Layouts

PageScrollView {
    id: page

    // ------------------------------------------------------------- mouse
    GlassCard {
        Layout.fillWidth: true
        visible: backend.kind === "mouse"
        title: "回报率"
        subtitle: "轮询频率越高越灵敏，也越耗电。"

        actions: [
            AppButton {
                text: "应用"
                variant: "secondary"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.applyRate()
            }
        ]

        Segmented {
            Layout.fillWidth: true
            items: backend.rateOptions
            currentIndex: backend.rateIndex
            enabled: backend.deviceAvailable && !backend.busy
            onActivated: function(index) { backend.rateIndex = index }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        visible: backend.kind === "mouse"
        title: "按键去抖"
        subtitle: "降低机械抖动带来的双击，过低可能导致连击。"

        actions: [
            AppButton {
                text: "应用"
                variant: "secondary"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.applyDebounce()
            }
        ]

        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            MSlider {
                Layout.fillWidth: true
                from: 0
                to: 30
                stepSize: 1
                value: backend.debounceMs
                enabled: backend.deviceAvailable && !backend.busy
                onMoved: backend.debounceMs = Math.round(value)
            }

            Rectangle {
                Layout.preferredWidth: 74
                Layout.preferredHeight: 34
                radius: 17
                color: Theme.inset

                Text {
                    anchors.centerIn: parent
                    text: backend.debounceMs + " ms"
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 12
                    font.weight: Font.DemiBold
                }
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        visible: backend.kind === "mouse"
        title: "休眠与抬起高度"
        subtitle: "休眠节省电量；LOD 决定鼠标离开桌面多高后停止追踪。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            SettingLabel {
                Layout.preferredWidth: 190
                title: "休眠时间"
                hint: "长时间不动后进入低功耗"
            }

            MSelect {
                Layout.preferredWidth: 210
                items: backend.sleepOptions
                currentIndex: backend.sleepIndex
                enabled: backend.deviceAvailable && !backend.busy
                onActivated: backend.sleepIndex = index
            }

            Item { Layout.fillWidth: true }

            AppButton {
                text: "应用"
                small: true
                variant: "secondary"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.applySleep()
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.hairline
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            SettingLabel {
                Layout.preferredWidth: 190
                title: "抬起高度"
                hint: "LOD 越低越适合快速甩枪"
            }

            Item { Layout.fillWidth: true }

            Segmented {
                Layout.preferredWidth: 360
                Layout.minimumWidth: 360
                items: backend.lodOptions
                currentIndex: backend.lodIndex
                enabled: backend.deviceAvailable && !backend.busy
                onActivated: backend.lodIndex = index
            }

            AppButton {
                text: "应用"
                small: true
                variant: "secondary"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.applyLod()
            }
        }
    }

    // ---------------------------------------------------------- keyboard
    GlassCard {
        Layout.fillWidth: true
        visible: backend.kind === "keyboard"
        title: "回报率与延迟"
        subtitle: "回报率和延迟模式会一并写入键盘性能配置。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            SettingLabel {
                Layout.preferredWidth: 190
                title: "回报率"
                hint: "有线模式最高 1000 Hz"
            }

            Item { Layout.fillWidth: true }

            Segmented {
                Layout.preferredWidth: 360
                Layout.minimumWidth: 360
                items: backend.rateOptions
                currentIndex: backend.rateIndex
                enabled: backend.deviceAvailable && !backend.busy
                onActivated: backend.rateIndex = index
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.hairline
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            SettingLabel {
                Layout.preferredWidth: 190
                title: "延迟模式"
                hint: "速度模式降低按键响应延迟"
            }

            Item { Layout.fillWidth: true }

            Segmented {
                Layout.preferredWidth: 360
                Layout.minimumWidth: 360
                items: backend.latencyOptions
                currentIndex: backend.latencyIndex
                enabled: backend.deviceAvailable && !backend.busy
                onActivated: backend.latencyIndex = index
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        visible: backend.kind === "keyboard"
        title: "休眠"
        subtitle: "无操作后关闭灯效并进入低功耗。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            SettingLabel {
                Layout.fillWidth: true
                title: "休眠时间"
                hint: "0 表示不休眠"
            }

            MSelect {
                Layout.preferredWidth: 220
                items: backend.sleepOptions
                currentIndex: backend.sleepIndex
                enabled: backend.deviceAvailable && !backend.busy
                onActivated: backend.sleepIndex = index
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        visible: backend.kind === "keyboard"
        title: "系统键"
        subtitle: "这些开关会直接写入键盘，不受当前操作系统影响。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 18

            SettingLabel {
                Layout.fillWidth: true
                title: "Win 键锁定"
                hint: "禁用左 Win 键，避免游戏中误触"
            }

            MSwitch {
                checked: backend.winKeyLocked
                enabled: backend.deviceAvailable && !backend.busy
                onToggled: backend.winKeyLocked = checked
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.hairline
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 18

            SettingLabel {
                Layout.fillWidth: true
                title: "Mac 模式"
                hint: "交换 Ctrl / Command 等按键布局"
            }

            MSwitch {
                checked: backend.macMode
                enabled: backend.deviceAvailable && !backend.busy
                onToggled: backend.macMode = checked
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        visible: backend.kind === "keyboard"
        title: "写入性能配置"
        subtitle: "修改会一次性写入键盘，并在写入后回读确认。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 12

            Text {
                Layout.fillWidth: true
                text: "当前：" + (backend.rateIndex >= 0 && backend.rateIndex < backend.rateOptions.length
                                 ? backend.rateOptions[backend.rateIndex] : "—")
                      + " · " + (backend.latencyIndex === 1 ? "速度模式" : "标准模式")
                      + " · 休眠 " + (backend.sleepIndex >= 0
                                      && backend.sleepIndex < backend.sleepOptions.length
                                      ? backend.sleepOptions[backend.sleepIndex] : "—")
                color: Theme.textSecondary
                font.family: Theme.fontFamily
                font.pixelSize: 11
                elide: Text.ElideRight
            }

            AppButton {
                text: "应用性能"
                variant: "primary"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.applyPerformance()
            }
        }
    }
}

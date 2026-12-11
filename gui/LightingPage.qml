import QtQuick
import QtQuick.Layouts

PageScrollView {
    id: page

    readonly property color lightColor: Theme.isHexColor(backend.lightColor)
                                        ? backend.lightColor : "#ffffff"

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 156
        radius: 20
        clip: true
        color: Theme.surface
        border.width: 1
        border.color: Theme.surfaceBorder

        gradient: Gradient {
            GradientStop { position: 0.0; color: Qt.rgba(1, 1, 1, 0.52) }
            GradientStop { position: 1.0; color: Qt.rgba(1, 1, 1, 0.22) }
        }

        Rectangle {
            width: 240
            height: 240
            radius: 120
            anchors.right: parent.right
            anchors.rightMargin: 40
            anchors.verticalCenter: parent.verticalCenter
            color: page.lightColor
            opacity: 0.16
        }

        RowLayout {
            anchors.fill: parent
            anchors.margins: 24
            spacing: 20

            ColumnLayout {
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignVCenter
                spacing: 5

                Text {
                    text: "LIGHTING PREVIEW"
                    color: Theme.textTertiary
                    font.family: Theme.fontFamily
                    font.pixelSize: 9
                    font.weight: Font.DemiBold
                    font.letterSpacing: 1.6
                }

                Text {
                    Layout.fillWidth: true
                    text: backend.lightModeName.length > 0 ? backend.lightModeName : "未读取灯效"
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 24
                    font.weight: Font.DemiBold
                    elide: Text.ElideRight
                }

                RowLayout {
                    spacing: 8

                    Rectangle {
                        width: 18
                        height: 18
                        radius: 9
                        color: page.lightColor
                        border.width: 1
                        border.color: Qt.rgba(0, 0, 0, 0.12)
                    }

                    Text {
                        text: backend.lightColor
                        color: Theme.textSecondary
                        font.family: Theme.fontFamily
                        font.pixelSize: 11
                        font.weight: Font.Medium
                        font.letterSpacing: 0.4
                    }

                    Text {
                        text: "· 亮度 " + backend.brightness + "% · 速度 " + (backend.lightSpeed + 1)
                        color: Theme.textTertiary
                        font.family: Theme.fontFamily
                        font.pixelSize: 10
                    }
                }
            }

            Item {
                Layout.preferredWidth: 150
                Layout.fillHeight: true

                DeviceGlyph {
                    anchors.centerIn: parent
                    width: 126
                    height: 126
                    kind: "keyboard"
                    opacity: 0.85
                }
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        title: "灯效模式"
        subtitle: "模式编号与亮度、速度会写入键盘；自定义模式用于逐键调色。"

        GridLayout {
            Layout.fillWidth: true
            columns: 4
            columnSpacing: 8
            rowSpacing: 8

            Repeater {
                model: backend.lightOptions

                Rectangle {
                    id: modeTile
                    required property int index
                    required property var modelData

                    Layout.fillWidth: true
                    Layout.preferredHeight: 44
                    radius: 12
                    color: backend.lightMode === index
                           ? Theme.textPrimary
                           : (modeTap.pressed ? Qt.rgba(0, 0, 0, 0.11)
                                              : (modeHover.hovered ? Qt.rgba(0, 0, 0, 0.07)
                                                                   : Qt.rgba(0, 0, 0, 0.035)))
                    scale: modeTap.pressed ? 0.96 : 1
                    Behavior on color {
                        ColorAnimation {
                            duration: modeHover.hovered || modeTap.pressed
                                      || backend.lightMode === index ? 130 : 0
                        }
                    }
                    Behavior on scale {
                        NumberAnimation {
                            duration: modeTap.pressed ? 90 : 0
                            easing.type: Easing.OutCubic
                        }
                    }

                    Text {
                        anchors.centerIn: parent
                        width: parent.width ? parent.width - 16 : 0
                        text: modeTile.modelData
                        horizontalAlignment: Text.AlignHCenter
                        elide: Text.ElideRight
                        color: backend.lightMode === modeTile.index
                               ? Theme.textOnDark : Theme.textPrimary
                        font.family: Theme.fontFamily
                        font.pixelSize: 11
                        font.weight: backend.lightMode === modeTile.index
                                     ? Font.DemiBold : Font.Normal
                    }

                    HoverHandler {
                        id: modeHover
                        enabled: backend.deviceAvailable && !backend.busy
                        cursorShape: Qt.PointingHandCursor
                    }

                    TapHandler {
                        id: modeTap
                        enabled: backend.deviceAvailable && !backend.busy
                        onTapped: backend.lightMode = modeTile.index
                    }
                }
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        title: "亮度与速度"
        subtitle: "部分灯效会锁定亮度、速度或颜色，这是设备固件的限制。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 14
            opacity: backend.lightBrightnessEnabled ? 1 : 0.38

            SettingLabel {
                Layout.preferredWidth: 170
                title: "亮度"
                hint: backend.lightBrightnessEnabled ? "0 – 100%" : "当前灯效不可调"
            }

            MSlider {
                Layout.fillWidth: true
                from: 0
                to: 100
                stepSize: 1
                value: backend.brightness
                activeColor: page.lightColor
                enabled: backend.deviceAvailable && !backend.busy
                         && backend.lightBrightnessEnabled
                onMoved: backend.brightness = Math.round(value)
            }

            Rectangle {
                Layout.preferredWidth: 62
                Layout.preferredHeight: 34
                radius: 17
                color: Theme.inset

                Text {
                    anchors.centerIn: parent
                    text: backend.brightness + "%"
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 12
                    font.weight: Font.DemiBold
                }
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
            opacity: backend.lightSpeedEnabled ? 1 : 0.38

            SettingLabel {
                Layout.preferredWidth: 170
                title: "速度"
                hint: backend.lightSpeedEnabled ? "动态灯效的播放速度" : "当前灯效不可调"
            }

            Segmented {
                Layout.fillWidth: true
                items: ["1", "2", "3", "4", "5"]
                currentIndex: backend.lightSpeed
                enabled: backend.deviceAvailable && !backend.busy
                         && backend.lightSpeedEnabled
                onActivated: backend.lightSpeed = index
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        title: "颜色"
        subtitle: "选择预设色或输入 #RRGGBB；多彩灯效会忽略该颜色。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 14
            opacity: backend.lightColorEnabled ? 1 : 0.38

            SettingLabel {
                Layout.preferredWidth: 170
                title: "单色"
                hint: backend.lightColorEnabled ? "灯效主色" : "当前灯效不可调"
            }

            ColorField {
                Layout.fillWidth: true
                value: backend.lightColor
                enabled: backend.deviceAvailable && !backend.busy
                         && backend.lightColorEnabled
                onColorEdited: function(color) { backend.lightColor = color }
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        title: "应用灯效"
        subtitle: "灯效、亮度和速度会一起写入，并回读确认。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 10

            Text {
                Layout.fillWidth: true
                text: "逐键调色请使用“逐键 RGB”页面，键盘会自动切换到自定义灯效。"
                color: Theme.textTertiary
                font.family: Theme.fontFamily
                font.pixelSize: 11
                wrapMode: Text.Wrap
            }

            AppButton {
                text: "备份配置"
                variant: "secondary"
                icon: "download"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.backup()
            }

            AppButton {
                text: "应用灯效"
                variant: "primary"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.applyLight()
            }
        }
    }
}

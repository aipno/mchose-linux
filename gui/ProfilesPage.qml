import QtQuick
import QtQuick.Layouts

PageScrollView {
    id: page

    GlassCard {
        Layout.fillWidth: true
        title: "板载配置"
        subtitle: "设备内置三组配置，切换后立即生效，不依赖电脑上的软件。"

        actions: [
            AppButton {
                text: "备份当前配置"
                variant: "secondary"
                icon: "download"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.backup()
            },
            AppButton {
                text: "切换配置"
                variant: "primary"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.applyProfile()
            }
        ]

        RowLayout {
            Layout.fillWidth: true
            spacing: 12

            Repeater {
                model: backend.profileOptions

                Rectangle {
                    id: profileCard
                    required property int index
                    required property var modelData

                    Layout.fillWidth: true
                    Layout.preferredHeight: 138
                    radius: 16
                    color: backend.profileIndex === index
                           ? Qt.rgba(1, 1, 1, 0.64)
                           : (profileHover.hovered ? Qt.rgba(1, 1, 1, 0.36)
                                                   : Qt.rgba(1, 1, 1, 0.20))
                    scale: profileTap.pressed ? 0.98 : 1
                    border.width: backend.profileIndex === index ? 1 : 1
                    border.color: backend.profileIndex === index
                                  ? Qt.rgba(0, 0, 0, 0.55)
                                  : Qt.rgba(1, 1, 1, 0.42)
                    Behavior on color {
                        ColorAnimation {
                            duration: profileHover.hovered || profileTap.pressed
                                      || backend.profileIndex === index ? 140 : 0
                        }
                    }
                    Behavior on scale {
                        NumberAnimation {
                            duration: profileTap.pressed ? 100 : 0
                            easing.type: Easing.OutCubic
                        }
                    }

                    ColumnLayout {
                        anchors.centerIn: parent
                        spacing: 7

                        Image {
                            Layout.alignment: Qt.AlignHCenter
                            width: 22
                            height: 22
                            source: Theme.icon("profiles")
                            opacity: backend.profileIndex === index ? 0.9 : 0.45
                        }

                        Text {
                            Layout.alignment: Qt.AlignHCenter
                            text: profileCard.modelData
                            color: Theme.textPrimary
                            font.family: Theme.fontFamily
                            font.pixelSize: 15
                            font.weight: Font.DemiBold
                        }

                        Text {
                            Layout.alignment: Qt.AlignHCenter
                            text: backend.profileIndex === profileCard.index ? "当前配置" : "点击选择"
                            color: Theme.textTertiary
                            font.family: Theme.fontFamily
                            font.pixelSize: 10
                        }
                    }

                    HoverHandler {
                        id: profileHover
                        enabled: backend.deviceAvailable && !backend.busy
                        cursorShape: Qt.PointingHandCursor
                    }

                    TapHandler {
                        id: profileTap
                        enabled: backend.deviceAvailable && !backend.busy
                        onTapped: backend.profileIndex = profileCard.index
                    }
                }
            }
        }

        Text {
            Layout.fillWidth: true
            text: "备份会保存设备的原始配置块到 ~/.local/state/mchose，写入设置前也会自动备份。"
            color: Theme.textTertiary
            font.family: Theme.fontFamily
            font.pixelSize: 11
            wrapMode: Text.Wrap
        }
    }
}

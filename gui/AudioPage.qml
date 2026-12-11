import QtQuick
import QtQuick.Layouts

PageScrollView {
    id: page

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 190
        radius: 20
        clip: true
        color: Theme.surface
        border.width: 1
        border.color: Theme.surfaceBorder

        gradient: Gradient {
            GradientStop { position: 0.0; color: Qt.rgba(1, 1, 1, 0.56) }
            GradientStop { position: 1.0; color: Qt.rgba(1, 1, 1, 0.22) }
        }

        Rectangle {
            width: 230
            height: 230
            radius: 115
            anchors.right: parent.right
            anchors.rightMargin: 60
            anchors.verticalCenter: parent.verticalCenter
            color: Theme.accentBlue
            opacity: 0.10
        }

        RowLayout {
            anchors.fill: parent
            anchors.margins: 28
            spacing: 20

            ColumnLayout {
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignVCenter
                spacing: 6

                Text {
                    text: "HEADSET"
                    color: Theme.textTertiary
                    font.family: Theme.fontFamily
                    font.pixelSize: 9
                    font.weight: Font.DemiBold
                    font.letterSpacing: 1.6
                }

                Text {
                    Layout.fillWidth: true
                    text: backend.name
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 28
                    font.weight: Font.DemiBold
                    elide: Text.ElideRight
                }

                Text {
                    Layout.fillWidth: true
                    text: backend.connection + (backend.firmware.length > 0
                                                ? " · 固件 " + backend.firmware : "")
                    color: Theme.textSecondary
                    font.family: Theme.fontFamily
                    font.pixelSize: 11
                    elide: Text.ElideRight
                }

                RowLayout {
                    Layout.topMargin: 4
                    spacing: 9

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
            }

            Item {
                Layout.preferredWidth: 150
                Layout.fillHeight: true

                DeviceGlyph {
                    anchors.centerIn: parent
                    width: 132
                    height: 132
                    kind: "headset"
                    opacity: 0.9
                }
            }
        }
    }

    GlassCard {
        Layout.fillWidth: true
        title: "音效模式"
        subtitle: "模式写入耳机后会回读确认，换电脑后仍然生效。"

        RowLayout {
            Layout.fillWidth: true
            spacing: 12

            Repeater {
                model: backend.audioOptions

                Rectangle {
                    id: audioCard
                    required property int index
                    required property var modelData

                    Layout.fillWidth: true
                    Layout.preferredHeight: 148
                    radius: 16
                    color: backend.audioMode === index
                           ? Theme.textPrimary
                           : (audioHover.hovered ? Qt.rgba(1, 1, 1, 0.46)
                                                 : Qt.rgba(1, 1, 1, 0.24))
                    scale: audioTap.pressed ? 0.985 : 1
                    border.width: 1
                    border.color: backend.audioMode === index
                                  ? Theme.textPrimary : Qt.rgba(1, 1, 1, 0.45)
                    Behavior on color {
                        ColorAnimation {
                            duration: audioHover.hovered || audioTap.pressed
                                      || backend.audioMode === index ? 160 : 0
                        }
                    }
                    Behavior on scale {
                        NumberAnimation {
                            duration: audioTap.pressed ? 110 : 0
                            easing.type: Easing.OutCubic
                        }
                    }

                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: 18
                        spacing: 5

                        Text {
                            text: "0" + (audioCard.index + 1)
                            color: backend.audioMode === audioCard.index
                                   ? Qt.rgba(1, 1, 1, 0.5) : Theme.textTertiary
                            font.family: Theme.fontFamily
                            font.pixelSize: 10
                            font.weight: Font.DemiBold
                            font.letterSpacing: 1
                        }

                        Item { Layout.fillHeight: true }

                        Text {
                            Layout.fillWidth: true
                            text: audioCard.modelData
                            color: backend.audioMode === audioCard.index
                                   ? Theme.textOnDark : Theme.textPrimary
                            font.family: Theme.fontFamily
                            font.pixelSize: 15
                            font.weight: Font.DemiBold
                            wrapMode: Text.Wrap
                        }

                        Text {
                            text: backend.audioMode === audioCard.index ? "当前模式" : "点击选择"
                            color: backend.audioMode === audioCard.index
                                   ? Qt.rgba(1, 1, 1, 0.45) : Theme.textTertiary
                            font.family: Theme.fontFamily
                            font.pixelSize: 10
                        }
                    }

                    HoverHandler {
                        id: audioHover
                        enabled: backend.deviceAvailable && !backend.busy
                        cursorShape: Qt.PointingHandCursor
                    }

                    TapHandler {
                        id: audioTap
                        enabled: backend.deviceAvailable && !backend.busy
                        onTapped: backend.audioMode = audioCard.index
                    }
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 12

            Text {
                Layout.fillWidth: true
                text: "当前选择："
                      + ((backend.audioMode >= 0 && backend.audioMode < backend.audioOptions.length)
                         ? backend.audioOptions[backend.audioMode] : "—")
                color: Theme.textSecondary
                font.family: Theme.fontFamily
                font.pixelSize: 11
            }

            AppButton {
                text: "应用音效模式"
                variant: "primary"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.applyAudioMode()
            }
        }
    }
}

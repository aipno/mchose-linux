import QtQuick
import QtQuick.Layouts

Rectangle {
    id: root

    implicitHeight: content.implicitHeight + 40
    radius: 22
    color: Theme.surface
    border.width: 1
    border.color: Theme.surfaceBorder

    gradient: Gradient {
        GradientStop { position: 0.0; color: Qt.rgba(1, 1, 1, 0.72) }
        GradientStop { position: 1.0; color: Qt.rgba(1, 1, 1, 0.44) }
    }

    ColumnLayout {
        id: content
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.margins: 20
        spacing: 14

        RowLayout {
            Layout.fillWidth: true
            spacing: 13

            Rectangle {
                Layout.preferredWidth: 54
                Layout.preferredHeight: 54
                radius: 17
                color: Qt.rgba(1, 1, 1, 0.42)
                border.width: 1
                border.color: Qt.rgba(1, 1, 1, 0.7)

                DeviceGlyph {
                    anchors.centerIn: parent
                    width: 36
                    height: 36
                    kind: backend.kind
                    opacity: backend.deviceAvailable ? 0.9 : 0.35
                }
            }

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 3

                Text {
                    Layout.fillWidth: true
                    text: backend.deviceAvailable ? backend.name : "未连接设备"
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 16
                    font.weight: Font.DemiBold
                    elide: Text.ElideRight
                }

                Text {
                    Layout.fillWidth: true
                    text: backend.deviceAvailable
                          ? backend.kindLabel + (backend.connection.length > 0
                                                 ? " · " + backend.connection : "")
                          : "插入接收器或键盘后刷新"
                    color: Theme.textSecondary
                    font.family: Theme.fontFamily
                    font.pixelSize: 11
                    elide: Text.ElideRight
                }
            }

            Text {
                visible: backend.deviceAvailable
                text: backend.battery + "%"
                color: Theme.textPrimary
                font.family: Theme.fontFamily
                font.pixelSize: 15
                font.weight: Font.DemiBold
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8
            visible: backend.deviceAvailable

            Text {
                text: "电量"
                color: Theme.textTertiary
                font.family: Theme.fontFamily
                font.pixelSize: 10
            }

            Rectangle {
                Layout.fillWidth: true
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
                text: backend.chargeStatus
                visible: text.length > 0
                color: Theme.textTertiary
                font.family: Theme.fontFamily
                font.pixelSize: 10
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 6
            visible: backend.deviceAvailable

            Text {
                Layout.fillWidth: true
                text: backend.firmware.length > 0 ? "固件 " + backend.firmware : "固件 —"
                color: Theme.textTertiary
                font.family: Theme.fontFamily
                font.pixelSize: 10
                elide: Text.ElideRight
            }

            Text {
                text: "用户态配置"
                color: Theme.textTertiary
                font.family: Theme.fontFamily
                font.pixelSize: 10
            }
        }

        MSelect {
            Layout.fillWidth: true
            visible: backend.deviceOptions.length > 1
            small: true
            items: backend.deviceOptions
            currentIndex: backend.deviceIndex
            onActivated: backend.selectDevice(index)
        }

        AppButton {
            Layout.fillWidth: true
            visible: !backend.deviceAvailable
            text: "刷新设备"
            icon: "refresh"
            variant: "secondary"
            onClicked: backend.refresh()
        }
    }
}

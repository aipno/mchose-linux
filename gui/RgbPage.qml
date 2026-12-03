import QtQuick
import QtQuick.Layouts

PageScrollView {
    id: page

    GlassCard {
        Layout.fillWidth: true
        title: "逐键 RGB"
        subtitle: "选择全部灯珠或单个按键，应用后键盘会自动切换到自定义灯效。"

        SettingLabel {
            Layout.fillWidth: true
            title: "调色范围"
            hint: "全部灯珠会覆盖 126 个 RGB 通道；单键只改对应灯珠。"
        }

        MSelect {
            Layout.fillWidth: true
            searchable: true
            items: backend.rgbTargetOptions
            currentIndex: backend.rgbTargetIndex
            enabled: backend.deviceAvailable && !backend.busy
            onActivated: backend.rgbTargetIndex = index
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: Theme.hairline
        }

        SettingLabel {
            Layout.fillWidth: true
            title: "颜色"
            hint: "十六进制颜色，例如 #ff5500。"
        }

        ColorField {
            Layout.fillWidth: true
            value: backend.rgbColor
            enabled: backend.deviceAvailable && !backend.busy
            onColorEdited: function(color) { backend.rgbColor = color }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 72
            radius: 14
            color: Qt.rgba(1, 1, 1, 0.26)
            border.width: 1
            border.color: Qt.rgba(1, 1, 1, 0.42)

            RowLayout {
                anchors.fill: parent
                anchors.margins: 16
                spacing: 14

                Rectangle {
                    Layout.preferredWidth: 40
                    Layout.preferredHeight: 40
                    radius: 20
                    color: Theme.isHexColor(backend.rgbColor) ? backend.rgbColor : "#ffffff"
                    border.width: 1
                    border.color: Qt.rgba(0, 0, 0, 0.12)
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2

                    Text {
                        text: "当前选择"
                        color: Theme.textTertiary
                        font.family: Theme.fontFamily
                        font.pixelSize: 10
                    }

                    Text {
                        Layout.fillWidth: true
                        text: ((backend.rgbTargetIndex >= 0
                                && backend.rgbTargetIndex < backend.rgbTargetOptions.length)
                               ? backend.rgbTargetOptions[backend.rgbTargetIndex] : "全部灯珠")
                              + " · " + backend.rgbColor
                        color: Theme.textPrimary
                        font.family: Theme.fontFamily
                        font.pixelSize: 12
                        font.weight: Font.DemiBold
                        elide: Text.ElideRight
                    }
                }

                AppButton {
                    text: "应用颜色"
                    variant: "primary"
                    enabled: backend.deviceAvailable && !backend.busy
                    onClicked: backend.applyRgb()
                }
            }
        }

        Text {
            Layout.fillWidth: true
            text: "逐键 RGB 会写入设备的自定义灯效槽位；之后仍可切回其他灯效模式。"
            color: Theme.textTertiary
            font.family: Theme.fontFamily
            font.pixelSize: 11
            wrapMode: Text.Wrap
        }
    }
}

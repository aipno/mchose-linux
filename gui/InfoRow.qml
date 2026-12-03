import QtQuick
import QtQuick.Layouts

RowLayout {
    id: root

    property string label: ""
    property string value: ""

    Layout.fillWidth: true
    spacing: 16

    Text {
        Layout.preferredWidth: 104
        text: root.label
        color: Theme.textTertiary
        font.family: Theme.fontFamily
        font.pixelSize: 11
    }

    Text {
        Layout.fillWidth: true
        text: root.value
        color: Theme.textPrimary
        font.family: Theme.fontFamily
        font.pixelSize: 12
        font.weight: Font.Medium
        elide: Text.ElideRight
    }
}

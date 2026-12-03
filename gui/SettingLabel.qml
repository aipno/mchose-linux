import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: root

    property string title: ""
    property string hint: ""

    spacing: 2

    Text {
        Layout.fillWidth: true
        text: root.title
        color: Theme.textPrimary
        font.family: Theme.fontFamily
        font.pixelSize: 13
        font.weight: Font.DemiBold
        elide: Text.ElideRight
    }

    Text {
        Layout.fillWidth: true
        visible: root.hint.length > 0
        text: root.hint
        color: Theme.textTertiary
        font.family: Theme.fontFamily
        font.pixelSize: 10
        wrapMode: Text.Wrap
    }
}

import QtQuick
import QtQuick.Controls.Basic

Rectangle {
    id: root

    readonly property string text: field.text

    signal textEdited(string query)

    implicitHeight: 40
    radius: 20
    color: field.activeFocus ? Theme.insetStrong : Theme.inset
    border.width: field.activeFocus ? 1 : 0
    border.color: Qt.rgba(0, 0, 0, 0.35)
    opacity: enabled ? 1 : 0.38

    Image {
        anchors.left: parent.left
        anchors.leftMargin: 15
        anchors.verticalCenter: parent.verticalCenter
        width: 15
        height: 15
        source: Theme.icon("search")
        opacity: 0.45
    }

    TextField {
        id: field
        anchors.fill: parent
        anchors.leftMargin: 40
        anchors.rightMargin: 14
        padding: 0
        background: null
        color: Theme.textPrimary
        placeholderText: "搜索按键…"
        placeholderTextColor: Theme.textTertiary
        font.family: Theme.fontFamily
        font.pixelSize: 13
        selectByMouse: true
        onTextChanged: root.textEdited(text)
    }
}

import QtQuick
import QtQuick.Layouts

Rectangle {
    id: root

    property string label: ""
    property string value: ""
    property string hint: ""
    property string icon: ""
    property color accentColor: Theme.textPrimary

    implicitHeight: 112
    radius: Theme.radiusCard
    color: Theme.surface
    border.width: 1
    border.color: Theme.surfaceBorder

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 20
        spacing: 5

        RowLayout {
            Layout.fillWidth: true

            Text {
                Layout.fillWidth: true
                text: root.label
                color: Theme.textSecondary
                font.family: Theme.fontFamily
                font.pixelSize: 11
                font.weight: Font.Medium
            }

            Image {
                visible: root.icon.length > 0
                width: 15
                height: 15
                source: root.icon.length > 0 ? Theme.icon(root.icon) : ""
                opacity: 0.35
            }
        }

        Text {
            Layout.fillWidth: true
            text: root.value
            color: root.accentColor
            font.family: Theme.fontFamily
            font.pixelSize: 24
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
            elide: Text.ElideRight
        }
    }
}

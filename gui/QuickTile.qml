import QtQuick
import QtQuick.Layouts

Rectangle {
    id: root

    property string title: ""
    property string description: ""
    property string icon: ""

    signal clicked()

    implicitHeight: 82
    radius: 16
    color: tileTap.pressed ? Qt.rgba(1, 1, 1, 0.66)
                           : (hover.hovered ? Qt.rgba(1, 1, 1, 0.54)
                                            : Qt.rgba(1, 1, 1, 0.30))
    scale: tileTap.pressed ? 0.985 : 1
    border.width: 1
    border.color: Qt.rgba(1, 1, 1, 0.48)
    Behavior on color {
        ColorAnimation { duration: hover.hovered || tileTap.pressed ? 130 : 0 }
    }
    Behavior on scale {
        NumberAnimation {
            duration: tileTap.pressed ? 110 : 0
            easing.type: Easing.OutCubic
        }
    }

    RowLayout {
        anchors.fill: parent
        anchors.margins: 16
        spacing: 13

        Rectangle {
            Layout.preferredWidth: 40
            Layout.preferredHeight: 40
            radius: 13
            color: Qt.rgba(0, 0, 0, 0.045)

            Image {
                anchors.centerIn: parent
                width: 18
                height: 18
                source: root.icon.length > 0 ? Theme.icon(root.icon) : ""
                opacity: 0.7
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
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
                text: root.description
                color: Theme.textTertiary
                font.family: Theme.fontFamily
                font.pixelSize: 10
                elide: Text.ElideRight
            }
        }

        Image {
            width: 14
            height: 14
            source: Theme.icon("chevron-right")
            opacity: 0.4
        }
    }

    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        id: tileTap
        onTapped: root.clicked()
    }
}

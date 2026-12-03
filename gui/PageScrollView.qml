import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Flickable {
    id: root

    clip: true
    contentWidth: width
    contentHeight: column.implicitHeight
    boundsBehavior: Flickable.StopAtBounds
    flickableDirection: Flickable.VerticalFlick

    default property alias content: column.data

    ColumnLayout {
        id: column
        width: root.width
        spacing: 16
    }

    ScrollBar.vertical: ScrollBar {
        id: bar
        policy: root.contentHeight > root.height + 1
                ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff
        width: 10

        contentItem: Rectangle {
            implicitWidth: 5
            radius: 2.5
            color: bar.pressed ? Qt.rgba(0, 0, 0, 0.32) : Qt.rgba(0, 0, 0, 0.16)
        }

        background: Item {}
    }
}

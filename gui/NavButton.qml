import QtQuick

Rectangle {
    id: root

    property string text: ""
    property string icon: ""
    property bool selected: false
    property string trailing: ""

    signal clicked()

    implicitHeight: 40
    implicitWidth: 200
    radius: 10
    color: selected ? Theme.navActive
                    : (hover.hovered ? Qt.rgba(0, 0, 0, 0.045) : "transparent")
    Behavior on color { ColorAnimation { duration: 150 } }

    Image {
        anchors.left: parent.left
        anchors.leftMargin: 13
        anchors.verticalCenter: parent.verticalCenter
        width: 17
        height: 17
        source: root.icon.length > 0 ? Theme.icon(root.icon) : ""
        opacity: root.selected ? 0.92 : 0.5
    }

    Text {
        anchors.left: parent.left
        anchors.leftMargin: 43
        anchors.right: trailer.left
        anchors.rightMargin: 8
        anchors.verticalCenter: parent.verticalCenter
        text: root.text
        elide: Text.ElideRight
        color: Theme.textPrimary
        font.family: Theme.fontFamily
        font.pixelSize: 13
        font.weight: root.selected ? Font.DemiBold : Font.Normal
    }

    Text {
        id: trailer
        anchors.right: parent.right
        anchors.rightMargin: 13
        anchors.verticalCenter: parent.verticalCenter
        text: root.trailing
        visible: text.length > 0
        color: Theme.textTertiary
        font.family: Theme.fontFamily
        font.pixelSize: 11
    }

    HoverHandler {
        id: hover
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        onTapped: root.clicked()
    }
}

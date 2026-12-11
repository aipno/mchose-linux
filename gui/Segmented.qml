import QtQuick
import QtQuick.Layouts

Item {
    id: root

    property var items: []
    property int currentIndex: 0
    property bool small: false

    signal activated(int index)

    implicitHeight: small ? 34 : 40
    implicitWidth: row.implicitWidth + 8
    opacity: enabled ? 1 : 0.38

    Rectangle {
        anchors.fill: parent
        radius: height / 2
        color: Qt.rgba(0, 0, 0, 0.055)
        border.width: 1
        border.color: Qt.rgba(1, 1, 1, 0.35)
    }

    RowLayout {
        id: row
        anchors.fill: parent
        anchors.margins: 4
        spacing: 4

        Repeater {
            model: root.items

            delegate: Rectangle {
                id: segment
                required property int index
                required property var modelData

                Layout.fillWidth: true
                Layout.fillHeight: true
                radius: height / 2
                color: root.currentIndex === index
                       ? "#ffffff"
                       : (segmentTap.pressed ? Qt.rgba(0, 0, 0, 0.085)
                                             : (segmentHover.hovered ? Qt.rgba(0, 0, 0, 0.045)
                                                                     : "transparent"))
                border.width: root.currentIndex === index ? 1 : 0
                border.color: Qt.rgba(0, 0, 0, 0.05)
                Behavior on color {
                    ColorAnimation {
                        duration: segmentHover.hovered || segmentTap.pressed
                                  || root.currentIndex === index ? 130 : 0
                    }
                }

                Text {
                    anchors.centerIn: parent
                    width: parent.width - 16
                    text: segment.modelData
                    horizontalAlignment: Text.AlignHCenter
                    elide: Text.ElideRight
                    color: root.currentIndex === segment.index
                           ? Theme.textPrimary : Theme.textSecondary
                    font.family: Theme.fontFamily
                    font.pixelSize: root.small ? 11 : 12
                    font.weight: root.currentIndex === segment.index
                                 ? Font.DemiBold : Font.Normal
                }

                HoverHandler {
                    id: segmentHover
                    enabled: root.enabled
                    cursorShape: Qt.PointingHandCursor
                }

                TapHandler {
                    id: segmentTap
                    enabled: root.enabled
                    onTapped: root.activated(segment.index)
                }
            }
        }
    }
}

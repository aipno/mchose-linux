import QtQuick
import QtQuick.Controls.Basic

Slider {
    id: control

    property color activeColor: Theme.textPrimary
    property color trackColor: Theme.track

    implicitHeight: 28
    padding: 0

    background: Rectangle {
        x: control.leftPadding
        y: control.topPadding + (control.availableHeight - height) / 2
        width: control.availableWidth
        height: 6
        radius: 3
        color: control.trackColor

        Rectangle {
            width: Math.max(0, control.visualPosition * parent.width)
            height: parent.height
            radius: 3
            color: control.activeColor
        }
    }

    handle: Rectangle {
        x: control.leftPadding + control.visualPosition
           * (control.availableWidth - width)
        y: control.topPadding + (control.availableHeight - height) / 2
        width: 20
        height: 20
        radius: 10
        color: "#ffffff"
        border.width: 1
        border.color: Qt.rgba(0, 0, 0, 0.12)

        Rectangle {
            anchors.centerIn: parent
            width: 7
            height: 7
            radius: 3.5
            color: control.activeColor
        }

        scale: control.pressed ? 1.12 : 1
        Behavior on scale { NumberAnimation { duration: 100 } }
    }
}

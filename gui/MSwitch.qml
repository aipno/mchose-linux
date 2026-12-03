import QtQuick
import QtQuick.Controls.Basic

Switch {
    id: control

    implicitWidth: 44
    implicitHeight: 26
    padding: 0
    opacity: enabled ? 1 : 0.38

    indicator: Rectangle {
        x: control.leftPadding
        y: control.topPadding + (control.availableHeight - height) / 2
        implicitWidth: 44
        implicitHeight: 26
        radius: 13
        color: control.checked ? Theme.textPrimary : Qt.rgba(0, 0, 0, 0.18)
        Behavior on color { ColorAnimation { duration: 160 } }

        Rectangle {
            x: control.checked ? parent.width - width - 4 : 4
            y: 4
            width: 18
            height: 18
            radius: 9
            color: "#ffffff"
            Behavior on x {
                NumberAnimation { duration: 170; easing.type: Easing.OutCubic }
            }
        }
    }

    contentItem: Item {
        implicitWidth: 0
        implicitHeight: 0
    }
}

import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Item {
    id: root

    property string value: "#ffffff"
    property bool showPresets: true

    signal colorEdited(string color)

    implicitHeight: 40
    implicitWidth: row.implicitWidth

    function commit() {
        const next = field.text.trim();
        if (Theme.isHexColor(next)) {
            field.text = next.toLowerCase();
            root.colorEdited(next.toLowerCase());
        } else {
            field.text = root.value;
        }
    }

    onValueChanged: {
        if (!field.activeFocus)
            field.text = value;
    }

    Component.onCompleted: field.text = value

    RowLayout {
        id: row
        anchors.fill: parent
        spacing: 10

        Rectangle {
            Layout.preferredWidth: 40
            Layout.preferredHeight: 40
            radius: 20
            color: Theme.isHexColor(root.value) ? root.value : "#ffffff"
            border.width: 1
            border.color: Qt.rgba(0, 0, 0, 0.12)

            Rectangle {
                anchors.fill: parent
                anchors.margins: 1
                radius: parent.radius - 1
                color: "transparent"
                border.width: 1
                border.color: Qt.rgba(1, 1, 1, 0.55)
            }
        }

        Rectangle {
            Layout.preferredWidth: 146
            Layout.preferredHeight: 40
            radius: 20
            color: field.activeFocus ? Theme.insetStrong : Theme.inset
            border.width: field.activeFocus ? 1 : 0
            border.color: Qt.rgba(0, 0, 0, 0.35)
            opacity: root.enabled ? 1 : 0.38

            TextField {
                id: field
                anchors.fill: parent
                anchors.leftMargin: 16
                anchors.rightMargin: 16
                padding: 0
                background: null
                color: Theme.textPrimary
                font.family: Theme.fontFamily
                font.pixelSize: 13
                font.weight: Font.Medium
                font.letterSpacing: 0.4
                placeholderText: "#RRGGBB"
                placeholderTextColor: Theme.textTertiary
                selectByMouse: true
                inputMethodHints: Qt.ImhNoAutoUppercase
                onEditingFinished: root.commit()
            }
        }

        Item { Layout.fillWidth: true }

        Row {
            visible: root.showPresets && root.width > 430
            spacing: 9
            Layout.alignment: Qt.AlignVCenter

            Repeater {
                model: Theme.colorPresets

                delegate: Rectangle {
                    required property var modelData

                    width: 24
                    height: 24
                    radius: 12
                    color: modelData
                    border.width: root.value.toLowerCase() === String(modelData).toLowerCase() ? 2 : 1
                    border.color: root.value.toLowerCase() === String(modelData).toLowerCase()
                                  ? Theme.textPrimary : Qt.rgba(0, 0, 0, 0.1)
                    scale: presetTap.pressed ? 0.92 : (presetHover.hovered ? 1.12 : 1)
                    Behavior on scale {
                        NumberAnimation {
                            duration: presetHover.hovered || presetTap.pressed ? 110 : 0
                        }
                    }

                    HoverHandler {
                        id: presetHover
                        enabled: root.enabled
                        cursorShape: Qt.PointingHandCursor
                    }

                    TapHandler {
                        id: presetTap
                        enabled: root.enabled
                        onTapped: {
                            field.text = modelData;
                            root.colorEdited(String(modelData));
                        }
                    }
                }
            }
        }
    }
}

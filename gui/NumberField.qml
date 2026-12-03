import QtQuick
import QtQuick.Controls.Basic

Rectangle {
    id: root

    property int value: 0
    property int from: 0
    property int to: 99999
    property int stepSize: 1
    property string suffix: ""

    signal valueEdited(int newValue)

    implicitWidth: 112
    implicitHeight: 40
    radius: 20
    color: Theme.inset
    border.width: field.activeFocus ? 1 : 0
    border.color: Qt.rgba(0, 0, 0, 0.45)
    opacity: enabled ? 1 : 0.38

    function commit() {
        let next = parseInt(field.text);
        if (isNaN(next))
            next = root.value;
        next = Math.max(root.from, Math.min(root.to, next));
        field.text = String(next);
        root.valueEdited(next);
    }

    onValueChanged: {
        if (!field.activeFocus)
            field.text = String(value);
    }

    Component.onCompleted: field.text = String(value)

    TextField {
        id: field
        anchors.fill: parent
        leftPadding: 16
        rightPadding: suffixText.width + 22
        padding: 0
        text: String(root.value)
        color: Theme.textPrimary
        font.family: Theme.fontFamily
        font.pixelSize: 13
        font.weight: Font.Medium
        horizontalAlignment: TextInput.AlignRight
        verticalAlignment: TextInput.AlignVCenter
        selectByMouse: true
        selectionColor: Theme.accentBlue
        selectedTextColor: "#ffffff"
        inputMethodHints: Qt.ImhDigitsOnly
        validator: IntValidator {
            bottom: root.from
            top: root.to
        }
        background: null
        onEditingFinished: root.commit()
        Keys.onUpPressed: {
            const next = Math.min(root.to, root.value + root.stepSize);
            field.text = String(next);
            root.valueEdited(next);
        }
        Keys.onDownPressed: {
            const next = Math.max(root.from, root.value - root.stepSize);
            field.text = String(next);
            root.valueEdited(next);
        }
    }

    Text {
        id: suffixText
        anchors.right: parent.right
        anchors.rightMargin: 16
        anchors.verticalCenter: parent.verticalCenter
        text: root.suffix
        color: Theme.textTertiary
        font.family: Theme.fontFamily
        font.pixelSize: 10
        font.weight: Font.DemiBold
        font.letterSpacing: 0.5
    }
}

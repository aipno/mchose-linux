import QtQuick

Rectangle {
    id: root

    property string text: ""
    property string icon: ""
    property string variant: "secondary" // primary | secondary | ghost | danger
    property bool small: false
    property bool iconOnly: false
    property bool strong: false

    signal clicked()

    readonly property bool isPrimary: variant === "primary"
    readonly property bool isDanger: variant === "danger"
    readonly property bool isGhost: variant === "ghost"
    readonly property int h: small ? 32 : 40
    readonly property int hPad: iconOnly ? 0 : (isPrimary ? 22 : (small ? 14 : 16))

    implicitHeight: h
    implicitWidth: iconOnly ? h : contentRow.implicitWidth + hPad * 2
    radius: h / 2
    opacity: enabled ? 1 : 0.38
    scale: tap.pressed && enabled ? 0.96 : 1

    color: {
        if (!enabled)
            return inset ? insetColor : baseColor();
        if (tap.pressed)
            return pressedColor();
        if (hover.hovered)
            return hoverColor();
        return baseColor();
    }
    border.width: !isPrimary && !isGhost && !isDanger && strong ? 1 : 0
    border.color: Qt.rgba(1, 1, 1, 0.65)

    readonly property bool inset: variant === "secondary" || isDanger
    readonly property color insetColor: isDanger ? Qt.rgba(0.92, 0.29, 0.24, 0.12)
                                                 : Qt.rgba(0, 0, 0, 0.04)

    function baseColor() {
        if (isPrimary)
            return Theme.accent;
        if (isGhost)
            return "transparent";
        return insetColor;
    }

    function hoverColor() {
        if (isPrimary)
            return Theme.accentHover;
        if (isDanger)
            return Qt.rgba(0.92, 0.29, 0.24, 0.18);
        if (isGhost)
            return Qt.rgba(0, 0, 0, 0.05);
        return Qt.rgba(0, 0, 0, 0.075);
    }

    function pressedColor() {
        // 近黑主按钮只能向亮部走；比 hover 再亮一档，按下才看得出来。
        if (isPrimary)
            return "#3d3d3d";
        if (isDanger)
            return Qt.rgba(0.92, 0.29, 0.24, 0.32);
        return Qt.rgba(0, 0, 0, 0.14);
    }

    Behavior on color {
        ColorAnimation {
            // 进入 hover/按下时渐变，离开时立即复位，避免新旧按钮同时播放动画。
            duration: tap.pressed ? 60 : (hover.hovered ? 160 : 0)
        }
    }
    Behavior on scale {
        NumberAnimation {
            duration: tap.pressed ? 80 : (hover.hovered ? 160 : 0)
            easing.type: Easing.OutCubic
        }
    }

    Row {
        id: contentRow
        anchors.centerIn: parent
        spacing: root.small ? 6 : 8

        Image {
            visible: root.icon.length > 0
            source: root.icon.length > 0 ? Theme.icon(root.icon) : ""
            width: root.small ? 14 : 16
            height: width
            anchors.verticalCenter: parent.verticalCenter
            opacity: root.isPrimary ? 0.9 : 0.65
        }

        Text {
            visible: !root.iconOnly && root.text.length > 0
            text: root.text
            anchors.verticalCenter: parent.verticalCenter
            color: root.isPrimary ? Theme.textOnDark
                                  : (root.isDanger ? Theme.danger : Theme.textPrimary)
            font.family: Theme.fontFamily
            font.pixelSize: root.small ? 12 : 13
            font.weight: root.isPrimary ? Font.DemiBold : Font.Medium
            verticalAlignment: Text.AlignVCenter
        }
    }

    HoverHandler {
        id: hover
        enabled: root.enabled
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        id: tap
        enabled: root.enabled
        onTapped: root.clicked()
    }
}

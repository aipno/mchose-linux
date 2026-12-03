pragma Singleton

import QtQuick

QtObject {
    readonly property string fontFamily: Qt.application.font.family

    // Text
    readonly property color textPrimary: "#151515"
    readonly property color textSecondary: "#70747d"
    readonly property color textTertiary: "#9a9da5"
    readonly property color textOnDark: "#ffffff"

    // Accents
    readonly property color accent: "#151515"
    readonly property color accentHover: "#2b2b2b"
    readonly property color accentBlue: "#226bee"
    readonly property color success: "#24b232"
    readonly property color warning: "#f08222"
    readonly property color danger: "#eb493d"

    // Surfaces
    readonly property color surface: Qt.rgba(1, 1, 1, 0.42)
    readonly property color surfaceStrong: Qt.rgba(1, 1, 1, 0.62)
    readonly property color surfaceHover: Qt.rgba(1, 1, 1, 0.32)
    readonly property color surfaceBorder: Qt.rgba(1, 1, 1, 0.55)
    readonly property color inset: Qt.rgba(0, 0, 0, 0.04)
    readonly property color insetHover: Qt.rgba(0, 0, 0, 0.07)
    readonly property color insetStrong: Qt.rgba(0, 0, 0, 0.09)
    readonly property color track: Qt.rgba(0, 0, 0, 0.09)
    readonly property color navActive: "#d8dae3"
    readonly property color panelTop: Qt.rgba(1, 1, 1, 0.34)
    readonly property color panelBottom: Qt.rgba(1, 1, 1, 0.14)
    readonly property color hairline: Qt.rgba(0, 0, 0, 0.08)

    // Metrics
    readonly property int radiusPanel: 26
    readonly property int radiusCard: 18
    readonly property int radiusControl: 20
    readonly property int radiusSmall: 10
    readonly property int headerHeight: 76
    readonly property int sidebarWidth: 300
    readonly property int pagePadding: 32
    readonly property int cardPadding: 24

    readonly property var stageColors: [
        "#eb493d", "#226bee", "#24b232", "#e5a100", "#1dbacc", "#a723ff"
    ]

    readonly property var colorPresets: [
        "#ffffff", "#eb493d", "#f08222", "#e5a100",
        "#24b232", "#1dbacc", "#226bee", "#a723ff"
    ]

    function icon(name) {
        return Qt.resolvedUrl("icons/" + name + ".svg");
    }

    function isHexColor(value) {
        return /^#[0-9a-fA-F]{6}$/.test(String(value || ""));
    }

    function batteryColor(level) {
        if (level <= 20)
            return danger;
        if (level <= 40)
            return warning;
        return textPrimary;
    }
}

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    id: window

    visible: true
    width: 1280
    height: 840
    minimumWidth: 1080
    minimumHeight: 700
    title: "MCHOSE HUB"
    color: "#eef0f4"

    property int currentPage: 0

    function pageAvailable(page) {
        if (!backend.deviceAvailable)
            return page === 0 || page === 8;
        if (backend.kind === "mouse")
            return [0, 1, 2, 3, 8].indexOf(page) >= 0;
        if (backend.kind === "keyboard")
            return [0, 2, 4, 5, 6, 8].indexOf(page) >= 0;
        if (backend.kind === "headset")
            return [0, 7, 8].indexOf(page) >= 0;
        return page === 0 || page === 8;
    }

    function goPage(page) {
        if (!pageAvailable(page) || page === currentPage)
            return;
        currentPage = page;
        pageIntro.restart();
    }

    function pageTitle(page) {
        switch (page) {
        case 1: return "DPI";
        case 2: return "性能";
        case 3: return "板载配置";
        case 4: return "灯光";
        case 5: return "改键";
        case 6: return "逐键 RGB";
        case 7: return "音效模式";
        case 8: return "设备信息";
        default: return "概览";
        }
    }

    function pageSubtitle(page) {
        switch (page) {
        case 1:
            return "六档灵敏度一次写入，当前档位可以单独切换";
        case 2:
            if (backend.kind === "keyboard")
                return "回报率、延迟、休眠与系统键设置";
            return "回报率、按键去抖、休眠与抬起高度";
        case 3:
            return "设备内置的三组板载配置";
        case 4:
            return "灯效、亮度、速度与单色";
        case 5:
            return "Default / Fn / Fn2 三层按键映射";
        case 6:
            return "为全部灯珠或单个按键设置颜色";
        case 7:
            return "游戏模式与音乐模式保存在耳机内部";
        case 8:
            return backend.deviceAvailable ? "固件、连接、备份与运行状态"
                                           : "设备状态与运行信息";
        default:
            return backend.deviceAvailable
                   ? backend.kindLabel + " · " + backend.connection
                   : "等待设备连接";
        }
    }

    Connections {
        target: backend

        function onDataChanged() {
            if (!window.pageAvailable(window.currentPage))
                window.currentPage = 0;
        }

        function onDevicesChanged() {
            if (!window.pageAvailable(window.currentPage))
                window.currentPage = 0;
        }
    }

    AppBackground {
        anchors.fill: parent
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: Theme.headerHeight

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 26
                anchors.rightMargin: 22
                spacing: 12

                Image {
                    Layout.preferredWidth: 34
                    Layout.preferredHeight: 34
                    source: Theme.icon("app-icon")
                    sourceSize.width: 128
                    sourceSize.height: 128
                    smooth: true
                }

                Text {
                    text: "MCHOSE"
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 16
                    font.weight: Font.Bold
                    font.letterSpacing: 2.2
                }

                Rectangle {
                    implicitWidth: 36
                    implicitHeight: 20
                    radius: 10
                    color: Theme.accent

                    Text {
                        anchors.centerIn: parent
                        text: "HUB"
                        color: Theme.textOnDark
                        font.family: Theme.fontFamily
                        font.pixelSize: 9
                        font.weight: Font.DemiBold
                        font.letterSpacing: 1.3
                    }
                }

                Rectangle {
                    Layout.preferredWidth: 1
                    Layout.preferredHeight: 14
                    color: Qt.rgba(0, 0, 0, 0.13)
                }

                Text {
                    text: "Linux 配置工具"
                    color: Theme.textSecondary
                    font.family: Theme.fontFamily
                    font.pixelSize: 11
                }

                Item { Layout.fillWidth: true }

                Rectangle {
                    implicitWidth: statusPill.implicitWidth + 26
                    implicitHeight: 34
                    radius: 17
                    color: Qt.rgba(1, 1, 1, 0.36)
                    border.width: 1
                    border.color: Qt.rgba(1, 1, 1, 0.58)

                    RowLayout {
                        id: statusPill
                        anchors.centerIn: parent
                        spacing: 8

                        Rectangle {
                            width: 6
                            height: 6
                            radius: 3
                            color: backend.deviceAvailable ? Theme.success : Theme.textTertiary
                        }

                        Text {
                            text: backend.deviceAvailable ? backend.name : "未连接设备"
                            color: Theme.textPrimary
                            font.family: Theme.fontFamily
                            font.pixelSize: 11
                            font.weight: Font.DemiBold
                            elide: Text.ElideRight
                        }

                        Rectangle {
                            visible: backend.deviceAvailable
                            width: 1
                            height: 10
                            color: Qt.rgba(0, 0, 0, 0.12)
                        }

                        Text {
                            visible: backend.deviceAvailable
                            text: backend.battery + "%"
                            color: Theme.textSecondary
                            font.family: Theme.fontFamily
                            font.pixelSize: 10
                        }
                    }
                }

                Image {
                    Layout.preferredWidth: 18
                    Layout.preferredHeight: 18
                    visible: backend.busy
                    source: Theme.icon("refresh")
                    opacity: 0.5

                    RotationAnimator on rotation {
                        running: backend.busy
                        loops: Animation.Infinite
                        from: 0
                        to: 360
                        duration: 900
                    }
                }

                AppButton {
                    iconOnly: true
                    icon: "refresh"
                    variant: "secondary"
                    enabled: !backend.busy
                    onClicked: backend.refresh()
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.leftMargin: 24
            Layout.rightMargin: 24
            Layout.bottomMargin: 24
            spacing: 18

            Sidebar {
                Layout.preferredWidth: Theme.sidebarWidth
                Layout.fillHeight: true
                currentPage: window.currentPage
                onPageRequested: function(page) { window.goPage(page) }
            }

            Item {
                Layout.fillWidth: true
                Layout.fillHeight: true

                Rectangle {
                    anchors.fill: parent
                    anchors.topMargin: 3
                    anchors.bottomMargin: -3
                    radius: Theme.radiusPanel
                    color: Qt.rgba(0, 0, 0, 0.055)
                }

                Rectangle {
                    id: panel
                    anchors.fill: parent
                    radius: Theme.radiusPanel
                    color: Theme.surface
                    border.width: 1
                    border.color: Qt.rgba(1, 1, 1, 0.72)

                    gradient: Gradient {
                        GradientStop { position: 0.0; color: Qt.rgba(1, 1, 1, 0.58) }
                        GradientStop { position: 1.0; color: Qt.rgba(1, 1, 1, 0.30) }
                    }

                    ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: Theme.pagePadding
                    spacing: 18

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 16

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 3

                            Text {
                                Layout.fillWidth: true
                                text: window.pageTitle(window.currentPage)
                                color: Theme.textPrimary
                                font.family: Theme.fontFamily
                                font.pixelSize: 24
                                font.weight: Font.Bold
                                elide: Text.ElideRight
                            }

                            Text {
                                Layout.fillWidth: true
                                text: window.pageSubtitle(window.currentPage)
                                color: Theme.textSecondary
                                font.family: Theme.fontFamily
                                font.pixelSize: 12
                                elide: Text.ElideRight
                            }
                        }

                        Rectangle {
                            visible: backend.deviceAvailable
                            implicitWidth: pageStatus.implicitWidth + 24
                            implicitHeight: 30
                            radius: 15
                            color: Qt.rgba(1, 1, 1, 0.32)
                            border.width: 1
                            border.color: Qt.rgba(1, 1, 1, 0.5)

                            RowLayout {
                                id: pageStatus
                                anchors.centerIn: parent
                                spacing: 7

                                Rectangle {
                                    width: 5
                                    height: 5
                                    radius: 2.5
                                    color: Theme.stageColors[Math.max(0, Math.min(5, backend.activeStage))]
                                    visible: backend.kind === "mouse"
                                }

                                Text {
                                    text: backend.kindLabel + " · " + backend.battery + "%"
                                    color: Theme.textSecondary
                                    font.family: Theme.fontFamily
                                    font.pixelSize: 10
                                    font.weight: Font.Medium
                                }
                            }
                        }
                    }

                    StackLayout {
                        id: pages
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        currentIndex: window.currentPage
                        opacity: 1
                        transform: Translate { id: pageShift; y: 0 }

                        OverviewPage {
                            onPageRequested: function(index) { window.goPage(index) }
                        }

                        DpiPage {}

                        PerformancePage {}

                        ProfilesPage {}

                        LightingPage {}

                        KeysPage {}

                        RgbPage {}

                        AudioPage {}

                        DevicePage {}
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 8

                        Rectangle {
                            width: 6
                            height: 6
                            radius: 3
                            color: backend.errorMessage.length > 0 ? Theme.danger
                                   : (backend.busy ? Theme.warning : Theme.success)
                        }

                        Text {
                            Layout.fillWidth: true
                            text: backend.errorMessage.length > 0
                                  ? backend.errorMessage
                                  : (backend.busy ? "正在与设备通信…"
                                     : (backend.statusMessage.length > 0
                                        ? backend.statusMessage
                                        : (backend.deviceAvailable
                                           ? "就绪 · 设置直接写入设备"
                                           : "等待设备连接")))
                            color: backend.errorMessage.length > 0 ? Theme.danger
                                                                   : Theme.textTertiary
                            font.family: Theme.fontFamily
                            font.pixelSize: 10
                            elide: Text.ElideRight
                        }

                        Text {
                            text: "mchose serve"
                            color: Theme.textTertiary
                            font.family: Theme.fontFamily
                            font.pixelSize: 9
                            font.letterSpacing: 0.6
                        }
                    }
                }
            }
        }
        }
    }

    ParallelAnimation {
        id: pageIntro
        NumberAnimation {
            target: pages
            property: "opacity"
            from: 0.2
            to: 1
            duration: 200
            easing.type: Easing.OutCubic
        }
        NumberAnimation {
            target: pageShift
            property: "y"
            from: 10
            to: 0
            duration: 250
            easing.type: Easing.OutCubic
        }
    }
}

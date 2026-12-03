import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Item {
    id: root

    property int currentPage: 0

    signal pageRequested(int page)

    implicitWidth: Theme.sidebarWidth

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        DeviceSummaryCard {
            Layout.fillWidth: true
            Layout.preferredHeight: implicitHeight
        }

        Item { Layout.preferredHeight: 18 }

        Flickable {
            id: navFlick
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            contentWidth: width
            contentHeight: navColumn.implicitHeight
            boundsBehavior: Flickable.StopAtBounds
            flickableDirection: Flickable.VerticalFlick

            ScrollBar.vertical: ScrollBar {
                id: navBar
                policy: navFlick.contentHeight > navFlick.height + 1
                        ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff
                width: 8

                contentItem: Rectangle {
                    implicitWidth: 5
                    radius: 2.5
                    color: navBar.pressed ? Qt.rgba(0, 0, 0, 0.28)
                                          : Qt.rgba(0, 0, 0, 0.14)
                }

                background: Item {}
            }

            ColumnLayout {
                id: navColumn
                width: navFlick.width - 6
                spacing: 0

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 5

                    Text {
                        Layout.leftMargin: 14
                        Layout.topMargin: 2
                        Layout.bottomMargin: 4
                        text: "设备"
                        color: Theme.textTertiary
                        font.family: Theme.fontFamily
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 1.1
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "概览"
                        icon: "overview"
                        selected: root.currentPage === 0
                        onClicked: root.pageRequested(0)
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: 16
                    spacing: 5
                    visible: backend.kind === "mouse"

                    Text {
                        Layout.leftMargin: 14
                        Layout.topMargin: 2
                        Layout.bottomMargin: 4
                        text: "鼠标设置"
                        color: Theme.textTertiary
                        font.family: Theme.fontFamily
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 1.1
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "DPI"
                        icon: "dpi"
                        trailing: backend.enabledStages + " 档"
                        selected: root.currentPage === 1
                        onClicked: root.pageRequested(1)
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "性能"
                        icon: "performance"
                        trailing: (backend.rateIndex >= 0
                                   && backend.rateIndex < backend.rateOptions.length)
                                  ? backend.rateOptions[backend.rateIndex] : ""
                        selected: root.currentPage === 2
                        onClicked: root.pageRequested(2)
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "板载配置"
                        icon: "profiles"
                        trailing: (backend.profileIndex >= 0
                                   && backend.profileIndex < backend.profileOptions.length)
                                  ? backend.profileOptions[backend.profileIndex] : ""
                        selected: root.currentPage === 3
                        onClicked: root.pageRequested(3)
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: 16
                    spacing: 5
                    visible: backend.kind === "keyboard"

                    Text {
                        Layout.leftMargin: 14
                        Layout.topMargin: 2
                        Layout.bottomMargin: 4
                        text: "键盘设置"
                        color: Theme.textTertiary
                        font.family: Theme.fontFamily
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 1.1
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "灯光"
                        icon: "light"
                        trailing: backend.lightModeName
                        selected: root.currentPage === 4
                        onClicked: root.pageRequested(4)
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "改键"
                        icon: "keys"
                        selected: root.currentPage === 5
                        onClicked: root.pageRequested(5)
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "逐键 RGB"
                        icon: "palette"
                        selected: root.currentPage === 6
                        onClicked: root.pageRequested(6)
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "性能"
                        icon: "performance"
                        trailing: (backend.rateIndex >= 0
                                   && backend.rateIndex < backend.rateOptions.length)
                                  ? backend.rateOptions[backend.rateIndex] : ""
                        selected: root.currentPage === 2
                        onClicked: root.pageRequested(2)
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: 16
                    spacing: 5
                    visible: backend.kind === "headset"

                    Text {
                        Layout.leftMargin: 14
                        Layout.topMargin: 2
                        Layout.bottomMargin: 4
                        text: "耳机设置"
                        color: Theme.textTertiary
                        font.family: Theme.fontFamily
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 1.1
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "音效模式"
                        icon: "audio"
                        trailing: (backend.audioMode >= 0
                                   && backend.audioMode < backend.audioOptions.length)
                                  ? backend.audioOptions[backend.audioMode] : ""
                        selected: root.currentPage === 7
                        onClicked: root.pageRequested(7)
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: 16
                    spacing: 5

                    Text {
                        Layout.leftMargin: 14
                        Layout.topMargin: 2
                        Layout.bottomMargin: 4
                        text: "通用"
                        color: Theme.textTertiary
                        font.family: Theme.fontFamily
                        font.pixelSize: 10
                        font.weight: Font.DemiBold
                        font.letterSpacing: 1.1
                    }

                    NavButton {
                        Layout.fillWidth: true
                        text: "设备信息"
                        icon: "device"
                        selected: root.currentPage === 8
                        onClicked: root.pageRequested(8)
                    }
                }

                Item { Layout.preferredHeight: 8 }
            }
        }

        Item { Layout.preferredHeight: 12 }

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: footer.implicitHeight + 28
            radius: 16
            color: Qt.rgba(1, 1, 1, 0.38)
            border.width: 1
            border.color: Qt.rgba(1, 1, 1, 0.55)

            ColumnLayout {
                id: footer
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                anchors.margins: 14
                spacing: 3

                Text {
                    text: "mchose-linux " + Qt.application.version
                    color: Theme.textSecondary
                    font.family: Theme.fontFamily
                    font.pixelSize: 11
                    font.weight: Font.DemiBold
                }

                Text {
                    Layout.fillWidth: true
                    text: "用户态配置 · 不写内核驱动"
                    color: Theme.textTertiary
                    font.family: Theme.fontFamily
                    font.pixelSize: 10
                    elide: Text.ElideRight
                }
            }
        }
    }
}

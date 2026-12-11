import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

PageScrollView {
    id: page

    property var filteredKeys: []

    function refreshFilter() {
        const query = search.text.trim().toLowerCase();
        const source = backend.keySlots;
        const out = [];
        for (let i = 0; i < source.length; ++i) {
            const slot = source[i];
            const key = String(slot.key || "");
            const name = String(slot.name || "");
            const index = String(slot.index);
            if (query === "" || key.toLowerCase().indexOf(query) >= 0
                    || name.toLowerCase().indexOf(query) >= 0
                    || index === query) {
                out.push({
                    orig: i,
                    key: key,
                    name: name,
                    index: slot.index,
                    value: slot.value
                });
            }
        }
        filteredKeys = out;
    }

    function slotField(field, fallback) {
        if (backend.keySlotIndex < 0 || backend.keySlotIndex >= backend.keySlots.length)
            return fallback;
        const value = backend.keySlots[backend.keySlotIndex][field];
        return (value === undefined || value === null || value === "") ? fallback : String(value);
    }

    Connections {
        target: backend
        function onKeysChanged() { page.refreshFilter() }
    }

    Component.onCompleted: refreshFilter()

    GlassCard {
        Layout.fillWidth: true
        title: "按键映射"
        subtitle: "选择层和键位，再选目标功能。“默认”表示恢复该键的默认行为。"

        actions: [
            Segmented {
                Layout.preferredWidth: 230
                items: backend.keyLayerOptions
                currentIndex: backend.keyLayerIndex
                enabled: backend.deviceAvailable && !backend.busy
                onActivated: function(index) {
                    backend.keyLayerIndex = index;
                    backend.loadKeys();
                }
            },
            AppButton {
                text: "读取"
                icon: "refresh"
                variant: "secondary"
                small: true
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.loadKeys()
            }
        ]

        RowLayout {
            id: keyLayout
            Layout.fillWidth: true
            spacing: 16
            visible: backend.keySlots.length > 0

            ColumnLayout {
                Layout.preferredWidth: 300
                Layout.minimumWidth: 300
                Layout.maximumWidth: 300
                spacing: 10

                SearchField {
                    id: search
                    Layout.fillWidth: true
                    enabled: backend.deviceAvailable && !backend.busy
                    onTextEdited: page.refreshFilter()
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 452
                    radius: 14
                    color: Qt.rgba(1, 1, 1, 0.20)
                    border.width: 1
                    border.color: Qt.rgba(1, 1, 1, 0.38)

                    ListView {
                        id: keyList
                        anchors.fill: parent
                        anchors.margins: 5
                        clip: true
                        model: page.filteredKeys
                        spacing: 2
                        boundsBehavior: Flickable.StopAtBounds

                        ScrollBar.vertical: ScrollBar {
                            policy: keyList.contentHeight > keyList.height + 1
                                ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff
                            width: 8
                            contentItem: Rectangle {
                                implicitWidth: 5
                                radius: 2.5
                                color: Qt.rgba(0, 0, 0, 0.18)
                            }
                            background: Item {}
                        }

                        delegate: Rectangle {
                            id: keyRow
                            required property var modelData

                            width: keyList.width
                            height: 44
                            radius: 10
                            color: backend.keySlotIndex === modelData.orig
                                   ? Qt.rgba(1, 1, 1, 0.62)
                                   : (keyTap.pressed ? Qt.rgba(1, 1, 1, 0.42)
                                                     : (keyHover.hovered ? Qt.rgba(1, 1, 1, 0.32)
                                                                         : "transparent"))
                            border.width: backend.keySlotIndex === modelData.orig ? 1 : 0
                            border.color: Qt.rgba(1, 1, 1, 0.7)
                            Behavior on color {
                                ColorAnimation {
                                    duration: keyHover.hovered || keyTap.pressed
                                              || backend.keySlotIndex === modelData.orig ? 110 : 0
                                }
                            }

                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 12
                                anchors.rightMargin: 10
                                spacing: 10

                                Text {
                                    Layout.preferredWidth: 62
                                    text: keyRow.modelData.key
                                    color: Theme.textPrimary
                                    font.family: Theme.fontFamily
                                    font.pixelSize: 12
                                    font.weight: Font.DemiBold
                                    elide: Text.ElideRight
                                }

                                Text {
                                    Layout.fillWidth: true
                                    text: keyRow.modelData.name
                                    color: Theme.textSecondary
                                    font.family: Theme.fontFamily
                                    font.pixelSize: 11
                                    elide: Text.ElideRight
                                }

                                Text {
                                    text: "#" + keyRow.modelData.index
                                    color: Theme.textTertiary
                                    font.family: Theme.fontFamily
                                    font.pixelSize: 10
                                }
                            }

                            HoverHandler {
                                id: keyHover
                                enabled: backend.deviceAvailable && !backend.busy
                                cursorShape: Qt.PointingHandCursor
                            }

                            TapHandler {
                                id: keyTap
                                enabled: backend.deviceAvailable && !backend.busy
                                onTapped: backend.keySlotIndex = keyRow.modelData.orig
                            }
                        }
                    }
                }
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: 502
                radius: 16
                color: Qt.rgba(1, 1, 1, 0.30)
                border.width: 1
                border.color: Qt.rgba(1, 1, 1, 0.45)

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 22
                    spacing: 13

                    RowLayout {
                        Layout.fillWidth: true

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2

                            Text {
                                text: page.slotField("key", "选择一个键位")
                                color: Theme.textPrimary
                                font.family: Theme.fontFamily
                                font.pixelSize: 22
                                font.weight: Font.DemiBold
                            }

                            Text {
                                text: "索引 " + page.slotField("index", "—")
                                      + " · 原始编码 " + page.slotField("value", "—")
                                color: Theme.textTertiary
                                font.family: Theme.fontFamily
                                font.pixelSize: 10
                            }
                        }

                        Rectangle {
                            implicitWidth: 72
                            implicitHeight: 30
                            radius: 15
                            color: Theme.inset

                            Text {
                                anchors.centerIn: parent
                                text: page.slotField("name", "默认")
                                color: Theme.textPrimary
                                font.family: Theme.fontFamily
                                font.pixelSize: 11
                                font.weight: Font.DemiBold
                            }
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 1
                        color: Theme.hairline
                    }

                    SettingLabel {
                        Layout.fillWidth: true
                        title: "目标功能"
                        hint: "支持功能名或原始 4 字节编码"
                    }

                    MSelect {
                        Layout.fillWidth: true
                        searchable: true
                        items: backend.keyTargetOptions
                        currentIndex: backend.keyTargetIndex
                        enabled: backend.deviceAvailable && !backend.busy
                                 && backend.keyTargetOptions.length > 0
                        onActivated: backend.keyTargetIndex = index
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 60
                        radius: 12
                        color: Qt.rgba(0, 0, 0, 0.035)

                        Text {
                            anchors.fill: parent
                            anchors.margins: 12
                            text: backend.keySelectionText.length > 0
                                  ? backend.keySelectionText
                                  : "选择键位后显示当前映射"
                            color: Theme.textSecondary
                            font.family: Theme.fontFamily
                            font.pixelSize: 10
                            elide: Text.ElideRight
                            wrapMode: Text.Wrap
                        }
                    }

                    Item { Layout.fillHeight: true }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Text {
                            Layout.fillWidth: true
                            text: "写入前会自动备份原始配置。"
                            color: Theme.textTertiary
                            font.family: Theme.fontFamily
                            font.pixelSize: 10
                        }

                        AppButton {
                            text: "应用改键"
                            variant: "primary"
                            enabled: backend.deviceAvailable && !backend.busy
                                     && backend.keySlots.length > 0
                            onClicked: backend.applyKey()
                        }
                    }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 220
            radius: 16
            color: Qt.rgba(1, 1, 1, 0.24)
            border.width: 1
            border.color: Qt.rgba(1, 1, 1, 0.4)
            visible: backend.keySlots.length === 0

            ColumnLayout {
                anchors.centerIn: parent
                spacing: 10

                Image {
                    Layout.alignment: Qt.AlignHCenter
                    width: 30
                    height: 30
                    source: Theme.icon("keys")
                    opacity: 0.45
                }

                Text {
                    Layout.alignment: Qt.AlignHCenter
                    text: backend.busy ? "正在读取按键映射…" : "尚未读取按键映射"
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 14
                    font.weight: Font.DemiBold
                }

                Text {
                    Layout.alignment: Qt.AlignHCenter
                    text: "读取当前层的 113 个键位，可能需要几秒钟。"
                    color: Theme.textTertiary
                    font.family: Theme.fontFamily
                    font.pixelSize: 11
                }

                AppButton {
                    Layout.alignment: Qt.AlignHCenter
                    text: "读取按键"
                    variant: "primary"
                    enabled: backend.deviceAvailable && !backend.busy
                    onClicked: backend.loadKeys()
                }
            }
        }
    }
}

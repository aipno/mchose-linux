import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic
import QtQuick.Layouts

Item {
    id: root

    property var items: []
    property int currentIndex: 0
    property string placeholder: "请选择"
    property bool searchable: false
    property bool small: false
    property var visibleItems: []
    property int pendingIndex: -1

    signal activated(int index)

    readonly property int displayIndex: pendingIndex >= 0 ? pendingIndex : currentIndex
    readonly property string currentText: (displayIndex >= 0 && displayIndex < items.length)
                                          ? String(items[displayIndex]) : placeholder
    readonly property real estimatedPopupHeight: Math.min((searchable ? 48 : 0)
                                                          + Math.min(items.length, 8) * 38 + 20, 340)
    readonly property bool openUp: {
        if (!Overlay.overlay)
            return false;
        const below = root.mapToItem(null, 0, root.height + 7).y;
        return below + estimatedPopupHeight > Overlay.overlay.height - 8;
    }

    onCurrentIndexChanged: pendingIndex = -1
    onItemsChanged: pendingIndex = -1
    implicitWidth: 200
    implicitHeight: small ? 34 : 40
    opacity: enabled ? 1 : 0.38

    function openPopup() {
        refreshModel();
        popup.open();
    }

    function refreshModel() {
        const query = searchable ? searchField.text.toLowerCase() : "";
        const out = [];
        for (let i = 0; i < items.length; ++i) {
            const label = String(items[i]);
            if (query === "" || label.toLowerCase().indexOf(query) >= 0)
                out.push({ text: label, index: i });
        }
        visibleItems = out;
    }

    Rectangle {
        id: field
        anchors.fill: parent
        radius: height / 2
        color: popup.visible || fieldTap.pressed ? Theme.insetStrong
                                                 : (hover.hovered ? Theme.insetHover
                                                                  : Qt.rgba(0, 0, 0, 0.06))
        border.width: popup.visible ? 1 : 0
        border.color: Qt.rgba(0, 0, 0, 0.35)
        Behavior on color {
            ColorAnimation {
                duration: hover.hovered || fieldTap.pressed || popup.visible ? 120 : 0
            }
        }
    }

    Text {
        id: label
        anchors.left: parent.left
        anchors.leftMargin: 16
        anchors.right: chevron.left
        anchors.rightMargin: 10
        anchors.verticalCenter: parent.verticalCenter
        text: root.currentText
        color: Theme.textPrimary
        font.family: Theme.fontFamily
        font.pixelSize: root.small ? 12 : 13
        elide: Text.ElideRight
    }

    Image {
        id: chevron
        anchors.right: parent.right
        anchors.rightMargin: 14
        anchors.verticalCenter: parent.verticalCenter
        width: 12
        height: 12
        source: Theme.icon("chevron-down")
        rotation: popup.visible ? 180 : 0
        opacity: 0.55
        Behavior on rotation { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }
    }

    HoverHandler {
        id: hover
        enabled: root.enabled
        cursorShape: Qt.PointingHandCursor
    }

    TapHandler {
        id: fieldTap
        enabled: root.enabled
        onTapped: root.openPopup()
    }

    Timer {
        id: pendingTimer
        interval: 2500
        onTriggered: root.pendingIndex = -1
    }

    Popup {
        id: popup
        y: root.openUp ? -estimatedPopupHeight - 7 : root.height + 7
        width: Math.max(root.width, root.searchable ? 280 : 180)
        padding: 6
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside

        onOpened: {
            root.refreshModel();
            if (root.searchable) {
                searchField.forceActiveFocus();
                searchField.text = "";
            }
            list.positionViewAtIndex(root.displayIndex, ListView.Contain);
        }

        background: Rectangle {
            radius: 16
            color: "#f9fafc"
            border.width: 1
            border.color: Qt.rgba(0, 0, 0, 0.09)
        }

        contentItem: ColumnLayout {
            spacing: 6

            Rectangle {
                visible: root.searchable
                Layout.fillWidth: true
                implicitHeight: 36
                radius: 12
                color: Qt.rgba(0, 0, 0, 0.055)

                Image {
                    anchors.left: parent.left
                    anchors.leftMargin: 12
                    anchors.verticalCenter: parent.verticalCenter
                    width: 14
                    height: 14
                    source: Theme.icon("search")
                    opacity: 0.45
                }

                TextField {
                    id: searchField
                    anchors.fill: parent
                    anchors.leftMargin: 34
                    anchors.rightMargin: 10
                    padding: 0
                    background: null
                    color: Theme.textPrimary
                    placeholderText: "搜索…"
                    placeholderTextColor: Theme.textTertiary
                    font.family: Theme.fontFamily
                    font.pixelSize: 12
                    selectByMouse: true
                    onTextChanged: root.refreshModel()
                }
            }

            ListView {
                id: list
                Layout.fillWidth: true
                implicitHeight: root.visibleItems.length > 0
                                ? Math.min(contentHeight, 288) : 38
                clip: true
                model: root.visibleItems
                boundsBehavior: Flickable.StopAtBounds

                delegate: Rectangle {
                    id: row
                    required property var modelData
                    width: list.width
                    height: 38
                    radius: 10
                    color: (root.displayIndex === modelData.index)
                           ? Qt.rgba(0, 0, 0, 0.075)
                           : (rowHover.hovered ? Qt.rgba(0, 0, 0, 0.045) : "transparent")

                    Text {
                        anchors.left: parent.left
                        anchors.leftMargin: 12
                        anchors.right: parent.right
                        anchors.rightMargin: 30
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData.text
                        color: Theme.textPrimary
                        font.family: Theme.fontFamily
                        font.pixelSize: 13
                        elide: Text.ElideRight
                    }

                    Image {
                        visible: root.displayIndex === modelData.index
                        anchors.right: parent.right
                        anchors.rightMargin: 12
                        anchors.verticalCenter: parent.verticalCenter
                        width: 13
                        height: 13
                        source: Theme.icon("check")
                    }

                    HoverHandler {
                        id: rowHover
                        cursorShape: Qt.PointingHandCursor
                    }

                    TapHandler {
                        onTapped: {
                            root.pendingIndex = modelData.index;
                            pendingTimer.restart();
                            root.activated(modelData.index);
                            popup.close();
                        }
                    }
                }
            }

            Text {
                visible: root.visibleItems.length === 0
                Layout.fillWidth: true
                Layout.preferredHeight: 32
                text: "没有匹配项"
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
                color: Theme.textTertiary
                font.family: Theme.fontFamily
                font.pixelSize: 12
            }
        }
    }
}

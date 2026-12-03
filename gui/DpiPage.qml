import QtQuick
import QtQuick.Layouts

PageScrollView {
    id: page

    property var dpiEdits: []

    function reloadDpi() {
        dpiEdits = backend.dpiValues.slice();
    }

    function setDpiValue(stage, value) {
        const next = dpiEdits.slice();
        while (next.length < 6)
            next.push(50);
        next[stage] = value;
        dpiEdits = next;
    }

    Connections {
        target: backend
        function onDpiChanged() { page.reloadDpi() }
    }

    Component.onCompleted: reloadDpi()

    GlassCard {
        Layout.fillWidth: true
        title: "六个 DPI 档位"
        subtitle: "一次写入全部六档并启用；当前档位可以单独切换，不必重写数值。"

        actions: [
            AppButton {
                text: "切换档位"
                variant: "secondary"
                enabled: backend.deviceAvailable && !backend.busy
                onClicked: backend.applyStage()
            },
            AppButton {
                text: "应用 DPI"
                variant: "primary"
                enabled: backend.deviceAvailable && !backend.busy && page.dpiEdits.length === 6
                onClicked: backend.applyDpi(page.dpiEdits)
            }
        ]

        Repeater {
            model: 6

            Rectangle {
                id: stageRow
                required property int index

                Layout.fillWidth: true
                implicitHeight: 64
                radius: 14
                color: backend.activeStage === index ? Qt.rgba(1, 1, 1, 0.56)
                                                     : (stageHover.hovered ? Qt.rgba(1, 1, 1, 0.22)
                                                                           : "transparent")
                border.width: backend.activeStage === index ? 1 : 0
                border.color: Qt.rgba(1, 1, 1, 0.75)
                Behavior on color { ColorAnimation { duration: 130 } }

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 14
                    anchors.rightMargin: 10
                    spacing: 12

                    Rectangle {
                        Layout.preferredWidth: 10
                        Layout.preferredHeight: 10
                        radius: 5
                        color: Theme.stageColors[stageRow.index]
                    }

                    ColumnLayout {
                        Layout.preferredWidth: 78
                        spacing: 1

                        Text {
                            text: "第 " + (stageRow.index + 1) + " 档"
                            color: Theme.textPrimary
                            font.family: Theme.fontFamily
                            font.pixelSize: 12
                            font.weight: Font.DemiBold
                        }

                        Text {
                            text: backend.activeStage === stageRow.index ? "当前档位" : "档位 " + (stageRow.index + 1)
                            color: Theme.textTertiary
                            font.family: Theme.fontFamily
                            font.pixelSize: 10
                        }
                    }

                    MSlider {
                        Layout.fillWidth: true
                        from: 50
                        to: Math.max(50, backend.dpiMax)
                        stepSize: 50
                        value: page.dpiEdits.length > stageRow.index ? page.dpiEdits[stageRow.index] : 50
                        activeColor: Theme.stageColors[stageRow.index]
                        enabled: backend.deviceAvailable && !backend.busy
                        onMoved: page.setDpiValue(stageRow.index,
                                                  Math.round(value / 50) * 50)
                    }

                    NumberField {
                        Layout.preferredWidth: 108
                        from: 50
                        to: Math.max(50, backend.dpiMax)
                        stepSize: 50
                        suffix: "DPI"
                        value: page.dpiEdits.length > stageRow.index ? page.dpiEdits[stageRow.index] : 50
                        enabled: backend.deviceAvailable && !backend.busy
                        onValueEdited: function(newValue) { page.setDpiValue(stageRow.index, newValue) }
                    }

                    AppButton {
                        Layout.preferredWidth: 86
                        text: backend.activeStage === stageRow.index ? "当前" : "设为当前"
                        variant: backend.activeStage === stageRow.index ? "primary" : "secondary"
                        small: true
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.activeStage = stageRow.index
                    }
                }

                HoverHandler {
                    id: stageHover
                }
            }
        }

        Text {
            Layout.fillWidth: true
            Layout.topMargin: 2
            text: "范围 50 – " + backend.dpiMax + "，步进 50。“应用 DPI”会写入全部六档；“切换档位”只应用当前选择。"
            color: Theme.textTertiary
            font.family: Theme.fontFamily
            font.pixelSize: 11
            wrapMode: Text.Wrap
        }
    }
}

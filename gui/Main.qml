import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root
    width: 980
    height: 860
    color: "#111318"

    property var dpiEdits: []

    function reloadDpi() {
        dpiEdits = backend.dpiValues.slice()
    }

    function setDpiValue(stage, value) {
        var next = dpiEdits.slice()
        while (next.length < 6)
            next.push(0)
        next[stage] = value
        dpiEdits = next
    }

    Connections {
        target: backend
        function onDpiChanged() {
            root.reloadDpi()
        }
    }

    Component.onCompleted: reloadDpi()

    component Card: Rectangle {
        Layout.fillWidth: true
        implicitHeight: body.implicitHeight + 36
        color: "#1b1e25"
        radius: 12
        border.width: 1
        border.color: "#2a2f3a"

        default property alias content: body.data

        ColumnLayout {
            id: body
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 18
            spacing: 12
        }
    }

    component SectionTitle: Label {
        font.pixelSize: 16
        font.bold: true
        color: "#eef1f7"
    }

    component Hint: Label {
        font.pixelSize: 12
        color: "#8b93a7"
    }

    ScrollView {
        anchors.fill: parent
        contentWidth: availableWidth
        clip: true

        ColumnLayout {
            width: root.width - 56
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 16

            Item {
                Layout.fillWidth: true
                Layout.preferredHeight: 24
            }

            Card {
                RowLayout {
                    Layout.fillWidth: true

                    ColumnLayout {
                        spacing: 2
                        SectionTitle {
                            text: backend.name
                        }
                        Hint {
                            text: backend.firmware.length > 0
                                  ? "固件 " + backend.firmware + " · " + backend.connection
                                  : (backend.deviceAvailable
                                     ? backend.connection
                                     : "连接设备后点刷新")
                        }
                    }

                    Item { Layout.fillWidth: true }

                    BusyIndicator {
                        running: backend.busy
                        visible: running
                        implicitWidth: 28
                        implicitHeight: 28
                    }

                    Button {
                        text: "刷新"
                        enabled: !backend.busy
                        onClicked: backend.refresh()
                    }
                }

                RowLayout {
                    visible: backend.deviceOptions.length > 0
                    Layout.fillWidth: true
                    Hint { text: "设备" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.deviceOptions
                        currentIndex: backend.deviceIndex
                        enabled: !backend.busy
                        onActivated: backend.selectDevice(index)
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "电量" }
                    ProgressBar {
                        Layout.fillWidth: true
                        from: 0
                        to: 100
                        value: backend.battery
                        background: Rectangle {
                            implicitHeight: 8
                            radius: 4
                            color: "#2a2f3a"
                        }
                        contentItem: Item {
                            Rectangle {
                                width: parent.width * (backend.battery / 100)
                                height: parent.height
                                radius: 4
                                color: backend.battery <= 20 ? "#ff6b6b" : "#6c8cff"
                            }
                        }
                    }
                    Hint {
                        text: backend.battery + "%"
                              + (backend.chargeStatus.length > 0
                                 ? " · " + backend.chargeStatus
                                 : "")
                    }
                }

                Hint {
                    text: backend.devicePath.length > 0
                          ? backend.devicePath + " · " + backend.connection
                          : "未连接"
                }
            }

            Card {
                visible: backend.isHeadset
                SectionTitle { text: "音效模式" }
                Hint {
                    text: "游戏模式 1 / 2 和音乐模式保存在耳机里，换电脑后仍然生效。"
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "模式" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.audioOptions
                        currentIndex: backend.audioMode
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.audioMode = index
                    }
                    Button {
                        text: "应用"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applyAudioMode()
                    }
                }
            }

            Card {
                visible: !backend.isKeyboard && !backend.isHeadset
                SectionTitle { text: "DPI" }
                Hint { text: "六个档位会一次写入鼠标并启用全部六档；当前档位可以单独切换。" }

                GridLayout {
                    Layout.fillWidth: true
                    columns: 3
                    columnSpacing: 16
                    rowSpacing: 10

                    Repeater {
                        model: 6

                        delegate: ColumnLayout {
                            required property int index

                            Layout.fillWidth: true
                            spacing: 4

                            Hint { text: "第 " + (index + 1) + " 档" }

                            SpinBox {
                                Layout.fillWidth: true
                                from: 50
                                to: backend.dpiMax
                                stepSize: 50
                                editable: true
                                value: root.dpiEdits.length > index ? root.dpiEdits[index] : 0
                                enabled: backend.deviceAvailable && !backend.busy
                                onValueModified: root.setDpiValue(index, value)
                            }
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "当前档位" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: ["第 1 档", "第 2 档", "第 3 档", "第 4 档", "第 5 档", "第 6 档"]
                        currentIndex: backend.activeStage
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.activeStage = index
                    }
                    Button {
                        text: "应用 DPI"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applyDpi(root.dpiEdits)
                    }
                    Button {
                        text: "切换档位"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applyStage()
                    }
                }
            }

            Card {
                visible: backend.isKeyboard
                SectionTitle { text: "灯光" }
                Hint { text: "颜色格式 #RRGGBB；逐键调色用 `mchose rgb` 或切换到最后一项。" }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "灯效" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.lightOptions
                        currentIndex: backend.lightMode
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.lightMode = index
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "亮度" }
                    SpinBox {
                        from: 0
                        to: 100
                        editable: true
                        value: backend.brightness
                        enabled: backend.deviceAvailable && !backend.busy
                        onValueModified: backend.brightness = value
                    }
                    Hint { text: "%" }
                    Item { Layout.fillWidth: true }
                    Hint { text: "速度" }
                    ComboBox {
                        model: ["1", "2", "3", "4", "5"]
                        currentIndex: backend.lightSpeed
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.lightSpeed = index
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "颜色" }
                    TextField {
                        Layout.fillWidth: true
                        text: backend.lightColor
                        placeholderText: "#RRGGBB"
                        enabled: backend.deviceAvailable && !backend.busy
                        onTextEdited: backend.lightColor = text
                        onEditingFinished: backend.lightColor = text
                    }
                    Button {
                        text: "应用灯光"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applyLight()
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Button {
                        text: "备份键盘配置"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.backup()
                    }
                }
            }

            Card {
                visible: backend.isKeyboard
                SectionTitle { text: "性能" }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "回报率" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.rateOptions
                        currentIndex: backend.rateIndex
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.rateIndex = index
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "休眠" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.sleepOptions
                        currentIndex: backend.sleepIndex
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.sleepIndex = index
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "延迟" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.latencyOptions
                        currentIndex: backend.latencyIndex
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.latencyIndex = index
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    CheckBox {
                        text: "Win 键锁定"
                        checked: backend.winKeyLocked
                        enabled: backend.deviceAvailable && !backend.busy
                        onToggled: backend.winKeyLocked = checked
                    }
                    CheckBox {
                        text: "Mac 模式"
                        checked: backend.macMode
                        enabled: backend.deviceAvailable && !backend.busy
                        onToggled: backend.macMode = checked
                    }
                    Item { Layout.fillWidth: true }
                    Button {
                        text: "应用性能"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applyPerformance()
                    }
                }
            }

            Card {
                visible: !backend.isKeyboard && !backend.isHeadset
                SectionTitle { text: "性能" }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "回报率" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.rateOptions
                        currentIndex: backend.rateIndex
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.rateIndex = index
                    }
                    Button {
                        text: "应用"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applyRate()
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "去抖" }
                    SpinBox {
                        from: 0
                        to: 30
                        editable: true
                        value: backend.debounceMs
                        enabled: backend.deviceAvailable && !backend.busy
                        onValueModified: backend.debounceMs = value
                    }
                    Hint { text: "ms" }
                    Item { Layout.fillWidth: true }
                    Button {
                        text: "应用"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applyDebounce()
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "休眠" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.sleepOptions
                        currentIndex: backend.sleepIndex
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.sleepIndex = index
                    }
                    Button {
                        text: "应用"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applySleep()
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "抬起高度" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.lodOptions
                        currentIndex: backend.lodIndex
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.lodIndex = index
                    }
                    Button {
                        text: "应用"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applyLod()
                    }
                }
            }

            Card {
                visible: !backend.isKeyboard && !backend.isHeadset
                SectionTitle { text: "板载配置" }
                RowLayout {
                    Layout.fillWidth: true
                    Hint { text: "配置" }
                    ComboBox {
                        Layout.fillWidth: true
                        model: backend.profileOptions
                        currentIndex: backend.profileIndex
                        enabled: backend.deviceAvailable && !backend.busy
                        onActivated: backend.profileIndex = index
                    }
                    Button {
                        text: "切换"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.applyProfile()
                    }
                    Button {
                        text: "备份当前配置"
                        enabled: backend.deviceAvailable && !backend.busy
                        onClicked: backend.backup()
                    }
                }
            }

            Card {
                RowLayout {
                    Layout.fillWidth: true
                    BusyIndicator {
                        running: backend.busy
                        visible: running
                        implicitWidth: 24
                        implicitHeight: 24
                    }
                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                        text: backend.errorMessage.length > 0
                              ? backend.errorMessage
                              : (backend.statusMessage.length > 0
                                 ? backend.statusMessage
                                 : (backend.deviceAvailable ? "就绪" : "尚未读取到设备"))
                        color: backend.errorMessage.length > 0 ? "#ff7b72" : "#8b93a7"
                    }
                }
            }

            Item {
                Layout.fillWidth: true
                Layout.preferredHeight: 24
            }
        }
    }
}

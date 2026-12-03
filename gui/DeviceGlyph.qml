import QtQuick

Image {
    id: root

    property string kind: "mouse"

    source: Theme.icon(kind === "keyboard" ? "device-keyboard"
                                          : (kind === "headset" ? "device-headset"
                                                                : "device-mouse"))
    sourceSize.width: 256
    sourceSize.height: 256
    fillMode: Image.PreserveAspectFit
    smooth: true
    mipmap: true
}

import QtQuick
import QtQuick.Layouts

Rectangle {
    id: card

    property string title: ""
    property string subtitle: ""
    property alias actions: actionsRow.data

    default property alias content: body.data

    implicitHeight: layout.implicitHeight + Theme.cardPadding * 2
    radius: Theme.radiusCard
    color: Theme.surface
    border.width: 1
    border.color: Theme.surfaceBorder

    gradient: Gradient {
        GradientStop { position: 0.0; color: Qt.rgba(1, 1, 1, 0.50) }
        GradientStop { position: 1.0; color: Qt.rgba(1, 1, 1, 0.30) }
    }

    ColumnLayout {
        id: layout
        anchors.fill: parent
        anchors.margins: Theme.cardPadding
        spacing: 18

        RowLayout {
            Layout.fillWidth: true
            spacing: 16
            visible: card.title.length > 0 || card.subtitle.length > 0
                     || actionsRow.children.length > 0

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 4
                visible: card.title.length > 0 || card.subtitle.length > 0

                Text {
                    Layout.fillWidth: true
                    text: card.title
                    color: Theme.textPrimary
                    font.family: Theme.fontFamily
                    font.pixelSize: 16
                    font.weight: Font.DemiBold
                    wrapMode: Text.Wrap
                }

                Text {
                    Layout.fillWidth: true
                    visible: card.subtitle.length > 0
                    text: card.subtitle
                    color: Theme.textSecondary
                    font.family: Theme.fontFamily
                    font.pixelSize: 12
                    lineHeight: 1.35
                    wrapMode: Text.Wrap
                }
            }

            RowLayout {
                id: actionsRow
                spacing: 8
            }
        }

        ColumnLayout {
            id: body
            Layout.fillWidth: true
            spacing: 14
        }
    }
}

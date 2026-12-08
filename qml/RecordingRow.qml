import QtQuick
import Mosaic.Controls

// Uma gravação na lista: o nome, a hora em que foi feita e, à direita, a
// duração; uma bandeirinha quando tem marcas.
Tilt {
    id: row

    required property string title
    required property real created
    required property bool marked
    property string durationText

    height: 72

    Column {
        anchors.left: parent.left
        anchors.right: right.left
        anchors.rightMargin: Theme.margin
        anchors.verticalCenter: parent.verticalCenter
        spacing: -2
        Text {
            width: parent.width
            text: row.title
            elide: Text.ElideRight
            color: Theme.foreground
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontMediumLarge
        }
        Text {
            text: Qt.formatTime(new Date(row.created * 1000), "HH:mm")
            color: Theme.subtle
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontSmall
        }
    }

    Row {
        id: right
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        spacing: 8
        Icon {
            anchors.verticalCenter: parent.verticalCenter
            visible: row.marked
            name: "flag"
            size: 16
            opacity: 0.6
        }
        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: row.durationText
            color: Theme.subtle
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontNormal
        }
    }
}

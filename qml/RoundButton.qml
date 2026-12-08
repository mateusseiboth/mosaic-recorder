import QtQuick
import Mosaic.Controls

// Botão redondo. `filled`: o disco na cor de destaque (gravar, tocar);
// senão o contorno na cor do texto dos controles de mídia. Pressionado:
// disco na cor do texto. `label` aparece embaixo, em minúsculas.
Tilt {
    id: b

    property string icon
    property real size: 64
    property bool filled: false
    property string label

    width: Math.max(size, caption.implicitWidth)
    height: size + (label ? caption.height + 6 : 0)

    Rectangle {
        id: disc
        width: b.size
        height: b.size
        radius: b.size / 2
        anchors.horizontalCenter: parent.horizontalCenter
        color: b.pressed ? Theme.foreground : b.filled ? Theme.accent : "transparent"
        border.color: b.filled && !b.pressed ? Theme.accent : Theme.foreground
        border.width: b.filled ? 0 : 2.5
        Icon {
            anchors.centerIn: parent
            name: b.icon
            size: b.size * (b.filled ? 0.4 : 0.42)
            // Sobre o disco na cor de destaque o glifo fica branco.
            color: b.pressed ? Theme.background : b.filled ? "#ffffff" : Theme.foreground
        }
    }
    Text {
        id: caption
        visible: b.label.length > 0
        anchors.top: disc.bottom
        anchors.topMargin: 6
        anchors.horizontalCenter: parent.horizontalCenter
        text: b.label.toLowerCase()
        color: Theme.foreground
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontSmall
    }
}

import QtQuick
import Mosaic.Controls

// Renomear: o nome atual na caixa, pronto para trocar. A extensão do
// arquivo fica como está.
Page {
    id: page

    property var recordings
    property string file
    property string title
    // Recebe o novo nome do arquivo.
    property var renamed: newFile => {}

    readonly property string name: box.text.trim()

    function save() {
        if (name.length === 0) return
        Qt.inputMethod.hide()
        const newFile = recordings.rename(file, name)
        if (!newFile) return
        page.renamed(newFile)
        page.stack.pop()
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: appTitle; x: Theme.pageMargin; y: Theme.margin; text: "Gravador de voz"; textStyle: "title" }
    Text {
        id: header
        x: Theme.pageMargin - 2
        anchors.top: appTitle.bottom
        anchors.topMargin: -6
        text: "renomear"
        color: Theme.foreground
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontPivotHeader
        font.weight: Font.Light
    }

    TextBox {
        id: box
        anchors { top: header.bottom; topMargin: Theme.margin * 2; left: parent.left; right: parent.right; leftMargin: Theme.pageMargin; rightMargin: Theme.pageMargin }
        header: "nome"
        text: page.title
        onAccepted: page.save()
        Component.onCompleted: forceActiveFocus()
    }

    AppBar {
        buttons: [
            AppBarButton { icon: "save"; text: "salvar"; enabled: page.name.length > 0; onClicked: page.save() },
            AppBarButton { icon: "dismiss"; text: "cancelar"; onClicked: page.stack.pop() }
        ]
    }
}

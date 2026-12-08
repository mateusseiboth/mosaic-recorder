import QtQuick
import Mosaic.Controls

// Uma gravação: o nome grande, quando foi feita, o tempo, a barra de
// progresso com as marcas e o botão redondo de tocar. As marcas ficam em
// lista embaixo; tocar numa vai até ela. Barra: renomear, excluir,
// compartilhar.
Page {
    id: page

    property var recordings
    property var player
    property string file
    property alias appBar: bar

    // Relida quando a lista muda (depois de renomear).
    readonly property var recording: {
        if (!recordings) return {}
        recordings.recordingsJson
        return JSON.parse(recordings.find(file))
    }
    readonly property var marks: recording.marks || []
    readonly property real total: player.recording ? player.duration : 0

    function formatCreated(secs) {
        const when = new Date(secs * 1000)
        return when.toLocaleDateString(Qt.locale("pt_BR"), "dddd, d 'de' MMMM 'de' yyyy") + "   " + Qt.formatTime(when, "HH:mm")
    }
    function rename() {
        player.pause()
        page.stack.push(Qt.resolvedUrl("RenamePage.qml"), {
            recordings: page.recordings, file: page.file, title: page.recording.title || "",
            renamed: newFile => { page.file = newFile }
        })
    }
    function remove() {
        player.stop()
        recordings.remove(file)
        page.stack.pop()
    }

    Component.onCompleted: if (recording.file) player.load(recording)
    Component.onDestruction: player.stop()

    Rectangle { anchors.fill: parent; color: Theme.background }

    Flickable {
        anchors { fill: parent; bottomMargin: 64.8 }
        contentHeight: body.height + Theme.pageMargin
        clip: true

        Column {
            id: body
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2

            Item { width: 1; height: Theme.margin }
            Label { text: "Gravador de voz"; textStyle: "title" }
            Text {
                width: parent.width
                text: page.recording.title || ""
                wrapMode: Text.Wrap
                maximumLineCount: 2
                elide: Text.ElideRight
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontExtraLarge
                font.weight: Font.Light
            }
            Text {
                width: parent.width
                text: page.recording.created ? page.formatCreated(page.recording.created) : ""
                elide: Text.ElideRight
                color: Theme.subtle
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontSmall
            }

            Item { width: 1; height: Theme.margin * 4 }

            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: page.recordings.formatDuration(page.player.position)
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: 72
                font.weight: Font.Light
            }

            Item { width: 1; height: Theme.margin * 2 }

            // Barra de progresso: toque ou arraste para ir a outro ponto.
            Item {
                id: seek
                width: parent.width
                height: 40
                readonly property real fraction: page.total > 0 ? page.player.position / page.total : 0

                Rectangle { anchors.verticalCenter: parent.verticalCenter; width: parent.width; height: 6; color: Theme.chromeLight }
                Rectangle { anchors.verticalCenter: parent.verticalCenter; width: seek.fraction * parent.width; height: 6; color: Theme.accent }
                // As marcas: um traço acima da barra.
                Repeater {
                    model: page.marks
                    delegate: Rectangle {
                        required property var modelData
                        width: 3
                        height: 14
                        y: parent.height / 2 - 14
                        x: page.total > 0 ? Math.min(seek.width - width, modelData / page.total * seek.width) : 0
                        color: Theme.foreground
                    }
                }
                Rectangle {
                    width: 10
                    height: 26
                    anchors.verticalCenter: parent.verticalCenter
                    x: seek.fraction * (parent.width - width)
                    color: Theme.foreground
                }
                MouseArea {
                    anchors.fill: parent
                    anchors.margins: -10
                    preventStealing: true
                    function jump(mx) { page.player.seek(Math.max(0, Math.min(1, (mx - 10) / seek.width)) * page.total) }
                    onPressed: (m) => jump(m.x)
                    onPositionChanged: (m) => jump(m.x)
                }
            }

            Item {
                width: parent.width
                height: elapsed.height
                Text {
                    id: elapsed
                    text: "0:00"
                    color: Theme.subtle
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSmall
                }
                Text {
                    anchors.right: parent.right
                    text: page.recordings.formatDuration(page.total)
                    color: Theme.subtle
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSmall
                }
            }

            Item { width: 1; height: Theme.margin * 3 }

            RoundButton {
                anchors.horizontalCenter: parent.horizontalCenter
                size: 110
                filled: true
                icon: page.player.playing ? "pause" : "play"
                onClicked: page.player.toggle()
            }

            Item { width: 1; height: Theme.margin * 3; visible: page.marks.length > 0 }

            Label { visible: page.marks.length > 0; text: "marcas"; textStyle: "mediumLarge"; color: Theme.accent }

            Repeater {
                model: page.marks
                delegate: Tilt {
                    required property var modelData
                    required property int index
                    width: parent ? parent.width : 0
                    height: 52
                    onClicked: { page.player.seek(modelData); page.player.play() }
                    Icon { id: flag; anchors.verticalCenter: parent.verticalCenter; name: "flag"; size: 22 }
                    Text {
                        anchors.left: flag.right
                        anchors.leftMargin: 14
                        anchors.verticalCenter: parent.verticalCenter
                        text: "marca " + (index + 1)
                        color: Theme.foreground
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontMediumLarge
                    }
                    Text {
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        text: page.recordings.formatDuration(modelData)
                        color: Theme.subtle
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontNormal
                    }
                }
            }
        }
    }

    AppBar {
        id: bar
        buttons: [
            AppBarButton { icon: "rename"; text: "renomear"; onClicked: page.rename() },
            AppBarButton { icon: "delete"; text: "excluir"; onClicked: confirm.show() },
            AppBarButton { icon: "share"; text: "compartilhar"; enabled: !page.recordings.demo; onClicked: page.recordings.share(page.file) }
        ]
    }

    MessageBox {
        id: confirm
        title: "Excluir gravação?"
        message: (page.recording.title || "") + " será excluída."
        buttons: ["excluir", "cancelar"]
        onClosed: (i) => { if (i === 0) page.remove() }
    }
}

import QtQuick
import Mosaic.Controls

// GRAVADOR DE VOZ: pivot gravar | gravações. A lista vem agrupada por dia,
// mais nova primeiro; tocar numa gravação abre o player.
Page {
    id: page

    property var recordings
    property var capture
    property var player
    property alias pivot: pivot

    // "hoje", "ontem" ou "sexta-feira, 4 de dezembro".
    function dayLabel(secs) {
        const when = new Date(secs * 1000)
        const startOf = d => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()
        const days = Math.round((startOf(new Date()) - startOf(when)) / 86400000)
        if (days === 0) return "hoje"
        if (days === 1) return "ontem"
        return when.toLocaleDateString(Qt.locale("pt_BR"), "dddd, d 'de' MMMM")
    }

    // As seções do ListView pedem papéis de modelo: um ListModel achatado.
    ListModel { id: rows }
    function rebuild() {
        rows.clear()
        for (const r of JSON.parse(recordings.recordingsJson)) {
            rows.append({ file: r.file, title: r.title, created: r.created, duration: r.duration_ms,
                          marked: r.marks.length > 0, day: dayLabel(r.created) })
        }
    }
    Connections {
        target: page.recordings
        function onRecordingsJsonChanged() { page.rebuild() }
    }
    Component.onCompleted: rebuild()

    function openRecording(file) {
        page.stack.push(Qt.resolvedUrl("PlaybackPage.qml"), { recordings: page.recordings, player: page.player, file: file })
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Pivot {
        id: pivot
        anchors.fill: parent
        title: "Gravador de voz"

        PivotItem {
            header: "gravar"
            RecordPanel {
                anchors.fill: parent
                recordings: page.recordings
                capture: page.capture
            }
        }

        PivotItem {
            header: "gravações"
            ListView {
                id: list
                anchors.fill: parent
                anchors.leftMargin: Theme.pageMargin
                anchors.rightMargin: Theme.pageMargin
                clip: true
                model: rows
                section.property: "day"
                section.delegate: Text {
                    required property string section
                    width: ListView.view.width
                    height: implicitHeight + Theme.margin * 1.5
                    verticalAlignment: Text.AlignBottom
                    text: section
                    color: Theme.accent
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMedium
                }
                delegate: RecordingRow {
                    required property string file
                    required property real duration
                    width: ListView.view.width
                    durationText: page.recordings.formatDuration(duration)
                    onClicked: page.openRecording(file)
                }
                footer: Item { width: 1; height: Theme.margin * 2 }
            }
            Label {
                visible: rows.count === 0
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                text: "Nenhuma gravação. Em gravar, toque no botão redondo para começar."
                textStyle: "subtle"
            }
        }
    }
}

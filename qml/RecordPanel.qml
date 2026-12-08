import QtQuick
import Mosaic.Controls

// "gravar": o tempo grande, a forma de onda ao vivo e o botão redondo de
// gravar no meio. Gravando, ele vira parar, e aparecem pausar e marcar.
Item {
    id: panel

    property var recordings
    property var capture

    readonly property bool idle: capture.mode === "idle"
    readonly property var statusTexts: ({ idle: "toque para gravar", recording: "gravando", paused: "pausado" })
    property var levels: []

    // Uma leitura do nível a cada 60 ms enquanto grava.
    Timer {
        interval: 60
        repeat: true
        running: panel.capture.mode === "recording"
        onTriggered: {
            const next = panel.levels.concat([panel.recordings.level(panel.capture.duration)])
            panel.levels = next.slice(Math.max(0, next.length - wave.bars))
        }
    }
    Connections {
        target: panel.capture
        function onModeChanged() { if (panel.capture.mode === "idle") panel.levels = [] }
    }

    Text {
        id: time
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height * 0.06
        text: panel.recordings.formatDuration(panel.capture.duration)
        color: Theme.foreground
        font.family: Theme.fontFamily
        font.pixelSize: 86
        font.weight: Font.Light
    }

    Text {
        id: status
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: time.bottom
        text: {
            const marks = panel.capture.marks.length
            const base = panel.statusTexts[panel.capture.mode]
            if (marks === 0) return base
            return base + "   " + (marks === 1 ? "1 marca" : marks + " marcas")
        }
        color: panel.capture.mode === "recording" ? Theme.accent : Theme.subtle
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontMedium
    }

    Waveform {
        id: wave
        anchors.top: status.bottom
        anchors.topMargin: Theme.margin * 3
        x: Theme.pageMargin
        width: parent.width - Theme.pageMargin * 2
        height: 120
        levels: panel.levels
    }

    RoundButton {
        id: record
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: wave.bottom
        anchors.topMargin: Theme.margin * 4
        size: 150
        filled: true
        icon: panel.idle ? "mic" : "stop"
        onClicked: panel.idle ? panel.capture.start() : panel.capture.stop()
    }

    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.top: record.bottom
        anchors.topMargin: Theme.margin * 3
        spacing: 90
        visible: !panel.idle
        RoundButton {
            size: 60
            icon: panel.capture.mode === "paused" ? "play" : "pause"
            label: panel.capture.mode === "paused" ? "continuar" : "pausar"
            onClicked: panel.capture.mode === "paused" ? panel.capture.resume() : panel.capture.pause()
        }
        RoundButton {
            size: 60
            icon: "flag"
            label: "marcar"
            onClicked: panel.capture.mark()
        }
    }
}

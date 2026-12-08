import QtQuick
import QtQuick.Window
import Mosaic.Controls
import Mosaic.Recorder

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Gravador de voz"

    Recordings { id: recordings }
    Capture { id: capture; recordings: recordings }
    Player { id: player; demo: recordings.demo }

    // De volta à frente: alguém pode ter mexido na pasta Gravações.
    Connections {
        target: Qt.application
        function onStateChanged() {
            if (Qt.application.state === Qt.ApplicationActive && capture.mode === "idle") recordings.refresh()
        }
    }

    PageStack {
        id: stack
        anchors.fill: parent
        anchors.topMargin: Qt.platform.pluginName === "wayland" ? 0 : 26
        Component.onCompleted: push(Qt.resolvedUrl("RecorderPage.qml"), { recordings: recordings, capture: capture, player: player })
    }

    // Algo que o usuário pediu não deu certo (renomear, excluir…).
    MessageBox {
        id: failure
        z: 200
        buttons: ["ok"]
    }
    Connections {
        target: recordings
        function onFailed(message) { failure.message = message; failure.show() }
    }

    // Development: `--screenshots=<dir>` walks through the main screens.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1300
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const page = () => stack.get(0)
            const steps = [
                () => save("record"),
                () => capture.start(),
                () => capture.mark(),
                () => {},
                () => save("recording"),
                () => capture.pause(),
                () => save("paused"),
                () => { capture.stop(); page().pivot.goTo(1) },
                () => save("recordings"),
                () => page().openRecording("Reunião de pauta.m4a"),
                () => { player.seek(300000); player.play() },
                () => save("playback"),
                () => { player.pause(); stack.currentItem.appBar.expanded = true },
                () => save("playback-menu"),
                () => { stack.currentItem.appBar.expanded = false; stack.currentItem.rename() },
                () => save("rename"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}

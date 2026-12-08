import QtQuick
import QtMultimedia

// Tocar uma gravação com o MediaPlayer. No modo demo (sem arquivos) um
// relógio faz o papel do player.
Item {
    id: player

    property bool demo: false
    property var recording: null
    property bool playing: false
    property real position: 0   // ms
    readonly property real duration: recording ? (demo || media.duration <= 0 ? recording.duration_ms : media.duration) : 0

    function load(r) {
        stop()
        recording = r
        if (!demo) media.source = r.url
    }
    function play() {
        if (!recording) return
        if (position >= duration) seek(0)
        if (!demo) media.play()
        playing = true
    }
    function pause() {
        if (!demo) media.pause()
        playing = false
    }
    function toggle() { playing ? pause() : play() }
    function seek(ms) {
        position = Math.max(0, Math.min(duration, ms))
        if (!demo) media.position = position
    }
    function stop() {
        if (!demo) media.stop()
        playing = false
        position = 0
    }

    MediaPlayer {
        id: media
        audioOutput: AudioOutput {}
        onPositionChanged: if (!player.demo) player.position = position
        onMediaStatusChanged: if (mediaStatus === MediaPlayer.EndOfMedia) { player.playing = false; player.position = player.duration }
        onErrorOccurred: (error, message) => console.warn("mosaic-recorder:", message)
    }

    Timer {
        interval: 100
        repeat: true
        running: player.demo && player.playing
        onTriggered: {
            player.position = Math.min(player.duration, player.position + interval)
            if (player.position >= player.duration) player.playing = false
        }
    }
}

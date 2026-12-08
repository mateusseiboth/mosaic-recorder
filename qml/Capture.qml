import QtQuick
import QtMultimedia

// A gravação: CaptureSession com AudioInput e MediaRecorder, num formato
// que o sistema saiba gravar (.m4a com AAC; senão .ogg com Opus ou Vorbis;
// por último .wav). No modo demo um relógio faz o papel do microfone.
Item {
    id: capture

    property var recordings
    readonly property bool demo: recordings ? recordings.demo : false

    // "idle" | "recording" | "paused" (not `state`: that is Item.state)
    property string mode: "idle"
    property real duration: 0       // ms
    property var marks: []          // ms
    property string path

    // Formatos em ordem de preferência.
    readonly property var formats: [
        { ext: "m4a", file: MediaFormat.MPEG4, codec: MediaFormat.AAC },
        { ext: "ogg", file: MediaFormat.Ogg, codec: MediaFormat.Opus },
        { ext: "ogg", file: MediaFormat.Ogg, codec: MediaFormat.Vorbis },
        { ext: "wav", file: MediaFormat.Wave, codec: MediaFormat.Wave }
    ]

    // O primeiro formato que dá para gravar; já fica no MediaRecorder.
    function chooseFormat() {
        for (const f of formats) {
            const format = recorder.mediaFormat
            format.fileFormat = f.file
            format.audioCodec = f.codec
            if (!format.isSupported(MediaFormat.Encode)) continue
            recorder.mediaFormat = format
            return f.ext
        }
        return "m4a"
    }

    function start() {
        if (mode !== "idle") return
        marks = []
        duration = 0
        const ext = demo ? "m4a" : chooseFormat()
        path = recordings.nextPath(ext)
        if (!path) return
        mode = "recording"
        if (demo) return
        recorder.outputLocation = "file://" + path
        recorder.record()
        recordings.startMeter()
    }
    function pause() {
        if (mode !== "recording") return
        mode = "paused"
        if (!demo) recorder.pause()
    }
    function resume() {
        if (mode !== "paused") return
        mode = "recording"
        if (!demo) recorder.record()
    }
    function stop() {
        if (mode === "idle") return
        mode = "idle"
        recordings.stopMeter()
        if (demo) return finish()
        // O arquivo só está completo quando o MediaRecorder parar de vez.
        recorder.stop()
    }
    function mark() {
        if (mode === "idle") return
        marks = marks.concat([Math.round(duration)])
    }
    function finish() {
        recordings.finish(path, Math.round(duration), JSON.stringify(marks))
        path = ""
    }

    MediaDevices { id: devices }

    CaptureSession {
        audioInput: AudioInput { device: devices.defaultAudioInput }
        recorder: MediaRecorder {
            id: recorder
            quality: MediaRecorder.HighQuality
            onDurationChanged: if (!capture.demo) capture.duration = duration
            onRecorderStateChanged: if (recorderState === MediaRecorder.StoppedState && capture.path) capture.finish()
            onErrorOccurred: (error, message) => {
                console.warn("mosaic-recorder:", message)
                capture.mode = "idle"
                capture.recordings.stopMeter()
            }
        }
    }

    Timer {
        interval: 100
        repeat: true
        running: capture.demo && capture.mode === "recording"
        onTriggered: capture.duration += interval
    }

    // Fechar o app gravando não perde a gravação.
    Component.onDestruction: stop()
}

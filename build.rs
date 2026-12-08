use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let files = [
        "qml/Main.qml",
        "qml/RecorderPage.qml",
        "qml/RecordPanel.qml",
        "qml/Capture.qml",
        "qml/Player.qml",
        "qml/Waveform.qml",
        "qml/RoundButton.qml",
        "qml/RecordingRow.qml",
        "qml/PlaybackPage.qml",
        "qml/RenamePage.qml",
    ]
    .map(QmlFile::from);
    CxxQtBuilder::new_qml_module(QmlModule::new("Mosaic.Recorder").qml_files(files))
        .qt_module("Quick")
        .include_dir("include")
        .file("src/bridge.rs")
        .build();
}

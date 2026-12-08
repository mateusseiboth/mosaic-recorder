# mosaic-recorder

The Voice Recorder app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile. It is modelled on the Voice Recorder of Windows 10 Mobile: a big round record button in the accent colour, the elapsed time in large light digits, a live waveform, pause and "mark this moment", and the list of recordings to play, rename, delete or share.

| Gravar | Gravando | Pausado | Gravações |
|---|---|---|---|
| ![Gravar](docs/screenshots/record.png) | ![Gravando](docs/screenshots/recording.png) | ![Pausado](docs/screenshots/paused.png) | ![Gravações](docs/screenshots/recordings.png) |

| Tocar | Barra aberta | Renomear |
|---|---|---|
| ![Tocar](docs/screenshots/playback.png) | ![Barra aberta](docs/screenshots/playback-menu.png) | ![Renomear](docs/screenshots/rename.png) |

(Screenshots use demo data: `MOSAIC_RECORDER_DEMO=1 cargo run -- --screenshots=docs/screenshots`.)

## What works

- **gravar**: tap the round button to record; it turns into stop. While recording: the time ("0:05", "12:30", "1:05:03"), "gravando" / "pausado", the live waveform, "pausar" / "continuar" and "marcar" (each mark is a moment of the recording, shown as "1 marca", "2 marcas"…).
- **gravações**: every recording, newest first, grouped by day ("hoje", "ontem", "sexta-feira, 4 de dezembro"), with the time it was made, a flag when it has marks, and its duration.
- **Tocar**: the name in large light type, the date, the position in large digits, a progress bar (tap or drag to jump) with the marks drawn on it, the round play / pause button, and the list of marks (tap one to play from there). App bar: "renomear", "excluir", "compartilhar" (an email with `xdg-email`, the recording attached).
- **Renomear**: the extension stays; "/" becomes "-"; if another recording already has that name, " (2)", " (3)"… is added.

## Recording

Recording uses QtMultimedia: a `CaptureSession` with an `AudioInput` (the default microphone) and a `MediaRecorder`. The format is the first one the system can encode, in this order:

| File | Codec |
|---|---|
| `.m4a` (MPEG-4) | AAC |
| `.ogg` | Opus |
| `.ogg` | Vorbis |
| `.wav` | PCM |

New recordings are named `Gravação.m4a`, `Gravação (2).m4a`… (a name counts as taken with any extension) and go to the `Gravações` folder inside the Music folder: `XDG_MUSIC_DIR` from `~/.config/user-dirs.dirs`, else what `xdg-user-dir MUSIC` answers, else `~/Música`. Leaving the app while recording stops and keeps the recording.

**The live waveform**: QtMultimedia does not give QML the level of what is being recorded, so a second reader of the microphone runs while recording, the first of `pw-record`, `parec` or `arecord` that starts (raw 8 kHz mono, 16 bits, to stdout). Each 50 ms becomes a bar (peak level on a decibel scale, -60 dBFS to 0). Without any of them the recording works and the waveform stays flat.

## Files

| Path | Contents |
|---|---|
| `~/Música/Gravações/*.m4a` (and `.ogg`, `.oga`, `.opus`, `.mp3`, `.wav`, `.aac`, `.flac`) | The recordings. Durations are read with [lofty](https://crates.io/crates/lofty). |
| `$XDG_DATA_HOME/mosaic/recorder-marks.json` (default `~/.local/share/mosaic/recorder-marks.json`) | The marks, kept out of the music folder |

```json
{"version":1,"marks":{"Gravação (2).m4a":[5000,62000]}}
```

The key is the file name, the values are milliseconds, sorted. Marks follow a rename and are dropped with the recording (or when its file is gone). Writes are atomic (temporary file, then rename). A file with another `version`, or that can't be parsed, reads as no marks.

Demo mode (`MOSAIC_RECORDER_DEMO=1`) shows made-up recordings and never opens the microphone or plays anything: a clock stands in for the recorder and the player, the waveform is synthetic, and renaming or deleting only changes the list on screen.

Part of Mosaic: see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls), [mosaic-music](https://github.com/mateusseiboth/mosaic-music) and [mosaic-settings](https://github.com/mateusseiboth/mosaic-settings).

## Building

Needs Rust, Qt 6 (Base, Declarative, Multimedia) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository. For the waveform, PipeWire's `pw-record` (or PulseAudio's `parec`, or ALSA's `arecord`).

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-recorder
cd mosaic-recorder
cargo run                           # records from the microphone
MOSAIC_RECORDER_DEMO=1 cargo run    # made-up recordings, no microphone
cargo test                          # names, durations, marks, listing, level meter
```

Install `target/release/mosaic-recorder` in `PATH` and `dist/org.mosaic.Recorder.desktop` in `/usr/share/applications`. The icon is `mic.svg` from mosaic-controls.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

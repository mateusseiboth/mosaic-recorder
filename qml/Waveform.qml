import QtQuick
import Mosaic.Controls

// A forma de onda ao vivo: uma barra por leitura do nível, a mais nova à
// direita, espelhada em torno da linha do meio. Parada: só a linha.
Canvas {
    id: wave

    property var levels: []
    property int bars: 56
    property color color: Theme.accent
    // A linha do meio, apagada, na cor do texto do tema.
    readonly property color lineColor: Theme.light ? Qt.rgba(0, 0, 0, 0.25) : Qt.rgba(1, 1, 1, 0.25)

    onLevelsChanged: requestPaint()
    onColorChanged: requestPaint()
    onLineColorChanged: requestPaint()

    onPaint: {
        const ctx = getContext("2d")
        ctx.reset()
        const mid = height / 2
        const step = width / bars
        const barWidth = Math.max(2, step * 0.55)
        ctx.fillStyle = wave.lineColor
        ctx.fillRect(0, mid - 0.5, width, 1)
        ctx.fillStyle = wave.color
        const start = bars - levels.length
        for (let i = 0; i < levels.length; i++) {
            const h = Math.max(2, levels[i] * height)
            ctx.fillRect((start + i) * step + (step - barWidth) / 2, mid - h / 2, barWidth, h)
        }
    }
}

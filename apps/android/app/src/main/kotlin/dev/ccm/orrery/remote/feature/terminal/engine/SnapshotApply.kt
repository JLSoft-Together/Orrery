package dev.ccm.orrery.remote.feature.terminal.engine

object TerminalResets {
    const val SNAPSHOT_RESET =
        "\u001b[?1049l\u001b[r\u001b[0m\u001b[?1l\u001b>\u001b[?2004l\u001b[?1000l" +
            "\u001b[?1002l\u001b[?1003l\u001b[?1006l\u001b[?6l\u001b[?7h\u001b[?25h"
    const val READY_RESET = "\u001b[0m\u001b[3J\u001b[2J\u001b[H"
    const val HOME = "\u001b[H"
}

fun TerminalEmulator.appendText(text: String) {
    val bytes = text.toByteArray(Charsets.UTF_8)
    append(bytes, 0, bytes.size)
}

fun TerminalEmulator.fitTo(columns: Int, rows: Int) {
    if (columns < 1 || rows < 1) return
    if (this.columns != columns || this.rows != rows) resize(columns, rows)
}

fun TerminalEmulator.clearBuffers() {
    for (buffer in listOf(altBuffer, mainBuffer)) {
        buffer.clearTranscript()
        buffer.blockSet(0, 0, buffer.columns, buffer.screenRows, ' '.code, TextStyle.NORMAL)
    }
}

fun TerminalEmulator.applySnapshot(columns: Int, rows: Int, data: ByteArray) {
    appendText(TerminalResets.SNAPSHOT_RESET)
    clearBuffers()
    appendText(TerminalResets.HOME)
    fitTo(columns, rows)
    append(data, 0, data.size)
}

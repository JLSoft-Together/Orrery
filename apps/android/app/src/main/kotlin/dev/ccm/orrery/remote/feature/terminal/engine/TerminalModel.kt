package dev.ccm.orrery.remote.feature.terminal.engine

class TerminalModel(
    columns: Int,
    rows: Int,
    scrollback: Int = TerminalEmulator.DEFAULT_TRANSCRIPT_ROWS,
    private val sliceBytes: Int = SLICE_BYTES,
) {
    private val lock = Any()
    private val emulator = TerminalEmulator(columns.coerceAtLeast(1), rows.coerceAtLeast(1), scrollback)
    private val freezer = RowFreezer()
    private var seq = 0L

    fun append(bytes: ByteArray, offset: Int = 0, length: Int = bytes.size) {
        var start = offset
        val end = offset + length
        while (start < end) {
            val len = minOf(sliceBytes, end - start)
            synchronized(lock) { emulator.append(bytes, start, len) }
            start += len
        }
    }

    fun resetForReady() = synchronized(lock) { emulator.appendText(TerminalResets.READY_RESET) }

    fun fit(columns: Int, rows: Int) = synchronized(lock) { emulator.fitTo(columns, rows) }

    fun applySnapshot(columns: Int, rows: Int, data: ByteArray) {
        synchronized(lock) {
            emulator.appendText(TerminalResets.SNAPSHOT_RESET)
            emulator.clearBuffers()
            emulator.appendText(TerminalResets.HOME)
            emulator.fitTo(columns, rows)
            freezer.clear()
        }
        append(data)
    }

    fun frame(): TerminalFrame = synchronized(lock) {
        val screen = emulator.screen
        TerminalFrame(
            seq = ++seq,
            columns = emulator.columns,
            rows = emulator.rows,
            screen = freezer.screen(screen),
            transcriptRows = screen.activeTranscriptRows,
            cursorRow = emulator.cursorRow,
            cursorCol = emulator.cursorCol,
            cursorVisible = emulator.isCursorEnabled,
            cursorStyle = emulator.cursorStyle,
            alternate = emulator.isAlternateBufferActive,
            reverseVideo = emulator.isReverseVideo,
            bracketedPaste = emulator.isBracketedPaste,
            applicationCursorKeys = emulator.isApplicationCursorKeys,
            scrollCounter = emulator.scrollCounter,
            title = emulator.title,
            damage = emulator.damage.consume(),
            bytesProcessed = emulator.bytesProcessed,
        )
    }

    fun history(from: Int, toExclusive: Int): List<FrozenRow> = synchronized(lock) {
        freezer.history(emulator.screen, from, toExclusive)
    }

    fun <T> read(block: (TerminalEmulator) -> T): T = synchronized(lock) { block(emulator) }

    companion object {
        const val SLICE_BYTES = 16 * 1024
    }
}

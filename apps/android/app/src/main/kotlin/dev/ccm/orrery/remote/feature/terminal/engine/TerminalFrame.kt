package dev.ccm.orrery.remote.feature.terminal.engine

class TerminalFrame(
    val seq: Long,
    val columns: Int,
    val rows: Int,
    val screen: List<FrozenRow>,
    val transcriptRows: Int,
    val cursorRow: Int,
    val cursorCol: Int,
    val cursorVisible: Boolean,
    val cursorStyle: Int,
    val alternate: Boolean,
    val reverseVideo: Boolean,
    val bracketedPaste: Boolean,
    val applicationCursorKeys: Boolean,
    val scrollCounter: Int,
    val title: String?,
    val damage: Damage,
    val bytesProcessed: Long,
) {
    fun screenText(): List<String> = screen.map { it.plainText() }
}

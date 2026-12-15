package dev.ccm.orrery.remote.feature.terminal.engine

internal object LineDrawing {
    private const val FROM = "_`0abcdefghijklmnopqrstuvwxyz{|}~"
    private const val TO = " ◆█▒␉␌\r␊°±\n␋┘┐┌└┼⎺⎻─⎼⎽├┤┴┬│≤≥π≠£·"

    fun map(codePoint: Int): Int {
        if (codePoint > 0x7e) return codePoint
        val i = FROM.indexOf(codePoint.toChar())
        return if (i < 0) codePoint else TO[i].code
    }
}

package dev.ccm.orrery.remote.feature.terminal.engine

import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.DECSET_ORIGIN_MODE

internal fun TerminalEmulator.nextTabStop(numTabs: Int): Int {
    var n = numTabs
    for (i in cursorCol + 1 until columns) if (tabStop[i] && --n == 0) return minOf(i, rightMargin)
    return rightMargin - 1
}

internal fun TerminalEmulator.setCursorPosition(x: Int, y: Int) {
    val origin = isDecset(DECSET_ORIGIN_MODE)
    val top = if (origin) topMargin else 0
    val bottom = if (origin) bottomMargin else rows
    val left = if (origin) leftMargin else 0
    val right = if (origin) rightMargin else columns
    setCursorRowCol(maxOf(top, minOf(top + y, bottom - 1)), maxOf(left, minOf(left + x, right - 1)))
}

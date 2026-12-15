package dev.ccm.orrery.remote.feature.terminal.engine

import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.DECSET_AUTOWRAP
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.DECSET_ORIGIN_MODE
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_NONE
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_STRING
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_STRING_ESC
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.MAX_OSC_LENGTH

internal class SavedScreenState {
    var row = 0
    var col = 0
    var effect = 0
    var foreColor = TextStyle.COLOR_INDEX_FOREGROUND
    var backColor = TextStyle.COLOR_INDEX_BACKGROUND
    var decFlags = 0
    var lineDrawingG0 = false
    var lineDrawingG1 = false
    var lineDrawingUsesG0 = true

    fun reset() {
        row = 0
        col = 0
        effect = 0
        foreColor = TextStyle.COLOR_INDEX_FOREGROUND
        backColor = TextStyle.COLOR_INDEX_BACKGROUND
        decFlags = 0
        lineDrawingG0 = false
        lineDrawingG1 = false
        lineDrawingUsesG0 = true
    }
}

internal fun TerminalEmulator.saveCursor() {
    val s = if (screen === mainBuffer) savedMain else savedAlt
    s.row = cursorRow
    s.col = cursorCol
    s.effect = effect
    s.foreColor = foreColor
    s.backColor = backColor
    s.decFlags = decsetFlags
    s.lineDrawingG0 = useLineDrawingG0
    s.lineDrawingG1 = useLineDrawingG1
    s.lineDrawingUsesG0 = useLineDrawingUsesG0
}

internal fun TerminalEmulator.restoreCursor() {
    val s = if (screen === mainBuffer) savedMain else savedAlt
    setCursorRowCol(s.row, s.col)
    effect = s.effect
    foreColor = s.foreColor
    backColor = s.backColor
    val mask = DECSET_AUTOWRAP or DECSET_ORIGIN_MODE
    decsetFlags = (decsetFlags and mask.inv()) or (s.decFlags and mask)
    useLineDrawingG0 = s.lineDrawingG0
    useLineDrawingG1 = s.lineDrawingG1
    useLineDrawingUsesG0 = s.lineDrawingUsesG0
}

internal fun TerminalEmulator.startString(osc: Boolean) {
    stringIsOsc = osc
    oscArgs.setLength(0)
    continueSequence(ESC_STRING)
}

internal fun TerminalEmulator.receiveString(b: Int) {
    when (b) {
        7 -> finishString()
        27 -> escapeState = ESC_STRING_ESC
        else -> if (stringIsOsc && oscArgs.length < MAX_OSC_LENGTH) oscArgs.appendCodePoint(b)
    }
}

internal fun TerminalEmulator.finishString() {
    escapeState = ESC_NONE
    if (!stringIsOsc) return
    val sep = oscArgs.indexOf(";")
    if (sep > 0) {
        val type = oscArgs.substring(0, sep).toIntOrNull()
        if (type == 0 || type == 2) title = oscArgs.substring(sep + 1)
    }
    oscArgs.setLength(0)
}

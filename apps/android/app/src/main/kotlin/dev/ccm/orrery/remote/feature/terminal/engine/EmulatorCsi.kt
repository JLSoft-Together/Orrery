package dev.ccm.orrery.remote.feature.terminal.engine

import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.DECSET_APPLICATION_KEYPAD
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.DECSET_ORIGIN_MODE
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_CSI
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_CSI_ARGS_SPACE
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_CSI_BIGGERTHAN
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_CSI_EXCLAMATION
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_CSI_IGNORED
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_CSI_QUESTIONMARK
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_PERCENT
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_POUND
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_SELECT_LEFT_PAREN
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator.Companion.ESC_SELECT_RIGHT_PAREN

internal fun TerminalEmulator.doEsc(b: Int) {
    when (b.toChar()) {
        '#' -> continueSequence(ESC_POUND)
        '(' -> continueSequence(ESC_SELECT_LEFT_PAREN)
        ')' -> continueSequence(ESC_SELECT_RIGHT_PAREN)
        '%' -> continueSequence(ESC_PERCENT)
        '7' -> saveCursor()
        '8' -> restoreCursor()
        'c' -> {
            reset()
            mainBuffer.clearTranscript()
            blockClear(0, 0, columns, rows)
            setCursorPosition(0, 0)
        }
        'D' -> doLinefeed()
        'E' -> {
            moveCursorCol(if (isDecset(DECSET_ORIGIN_MODE)) leftMargin else 0)
            doLinefeed()
        }
        'F' -> setCursorRowCol(0, bottomMargin - 1)
        'H' -> tabStop[cursorCol] = true
        'M' -> if (cursorRow <= topMargin) {
            screen.blockCopy(leftMargin, topMargin, rightMargin - leftMargin, bottomMargin - (topMargin + 1), leftMargin, topMargin + 1)
            blockClear(leftMargin, topMargin, rightMargin - leftMargin)
        } else {
            cursorRow--
        }
        '[' -> continueSequence(ESC_CSI)
        '=' -> setDecset(DECSET_APPLICATION_KEYPAD, true)
        '>' -> setDecset(DECSET_APPLICATION_KEYPAD, false)
        ']' -> startString(osc = true)
        'P', '_', '^', 'X' -> startString(osc = false)
        else -> Unit
    }
}

internal fun TerminalEmulator.doCsiIgnored(b: Int) {
    if (b in 0x20..0x3F) continueSequence(escapeState)
}

internal fun TerminalEmulator.doCsi(b: Int) {
    when (b.toChar()) {
        '!' -> continueSequence(ESC_CSI_EXCLAMATION)
        '"', '\'', '$', '*' -> continueSequence(ESC_CSI_IGNORED)
        '@' -> {
            aboutToAutoWrap = false
            val after = columns - cursorCol
            val insert = minOf(getArg0(1), after)
            screen.blockCopy(cursorCol, cursorRow, after - insert, 1, cursorCol + insert, cursorRow)
            blockClear(cursorCol, cursorRow, insert)
        }
        'A' -> moveCursorRow(maxOf(0, cursorRow - getArg0(1)))
        'B' -> moveCursorRow(minOf(rows - 1, cursorRow + getArg0(1)))
        'C', 'a' -> moveCursorCol(minOf(rightMargin - 1, cursorCol + getArg0(1)))
        'D' -> moveCursorCol(maxOf(leftMargin, cursorCol - getArg0(1)))
        'E' -> setCursorPosition(0, cursorRow + getArg0(1))
        'F' -> setCursorPosition(0, cursorRow - getArg0(1))
        'G' -> moveCursorCol(minOf(maxOf(1, getArg0(1)), columns) - 1)
        'H', 'f' -> setCursorPosition(getArg1(1) - 1, getArg0(1) - 1)
        'I' -> moveCursorCol(nextTabStop(getArg0(1)))
        'J' -> {
            when (getArg0(0)) {
                0 -> {
                    blockClear(cursorCol, cursorRow, columns - cursorCol)
                    blockClear(0, cursorRow + 1, columns, rows - (cursorRow + 1))
                }
                1 -> {
                    blockClear(0, 0, columns, cursorRow)
                    blockClear(0, cursorRow, cursorCol + 1)
                }
                2 -> blockClear(0, 0, columns, rows)
                3 -> mainBuffer.clearTranscript()
                else -> return
            }
            aboutToAutoWrap = false
        }
        'K' -> {
            when (getArg0(0)) {
                0 -> blockClear(cursorCol, cursorRow, columns - cursorCol)
                1 -> blockClear(0, cursorRow, cursorCol + 1)
                2 -> blockClear(0, cursorRow, columns)
                else -> return
            }
            aboutToAutoWrap = false
        }
        'L' -> {
            val after = bottomMargin - cursorRow
            val insert = minOf(getArg0(1), after)
            screen.blockCopy(0, cursorRow, columns, after - insert, 0, cursorRow + insert)
            blockClear(0, cursorRow, columns, insert)
        }
        'M' -> {
            aboutToAutoWrap = false
            val after = bottomMargin - cursorRow
            val delete = minOf(getArg0(1), after)
            val move = after - delete
            screen.blockCopy(0, cursorRow + delete, columns, move, 0, cursorRow)
            blockClear(0, cursorRow + move, columns, delete)
        }
        'P' -> {
            aboutToAutoWrap = false
            val after = columns - cursorCol
            val delete = minOf(getArg0(1), after)
            val move = after - delete
            screen.blockCopy(cursorCol + delete, cursorRow, move, 1, cursorCol, cursorRow)
            blockClear(cursorCol + move, cursorRow, delete)
        }
        'S' -> repeat(getArg0(1)) { scrollDownOneLine() }
        'T' -> if (argIndex == 0) {
            val region = bottomMargin - topMargin
            val n = minOf(region, getArg0(1))
            screen.blockCopy(leftMargin, topMargin, rightMargin - leftMargin, region - n, leftMargin, topMargin + n)
            blockClear(leftMargin, topMargin, rightMargin - leftMargin, n)
        }
        'X' -> {
            aboutToAutoWrap = false
            screen.blockSet(cursorCol, cursorRow, minOf(getArg0(1), columns - cursorCol), 1, ' '.code, style())
        }
        'Z' -> {
            var n = getArg0(1)
            var newCol = leftMargin
            for (i in cursorCol - 1 downTo 0) {
                if (tabStop[i] && --n == 0) {
                    newCol = maxOf(i, leftMargin)
                    break
                }
            }
            cursorCol = newCol
        }
        '?' -> continueSequence(ESC_CSI_QUESTIONMARK)
        '>' -> continueSequence(ESC_CSI_BIGGERTHAN)
        '<', '=' -> continueSequence(ESC_CSI_IGNORED)
        '`' -> setCursorPosition(getArg0(1) - 1, cursorRow)
        'b' -> if (lastEmittedCodePoint != -1) repeat(getArg0(1)) { emitCodePoint(lastEmittedCodePoint) }
        'd' -> moveCursorRow(minOf(maxOf(1, getArg0(1)), rows) - 1)
        'e' -> setCursorPosition(cursorCol, cursorRow + getArg0(1))
        'g' -> when (getArg0(0)) {
            0 -> tabStop[cursorCol] = false
            3 -> tabStop.fill(false)
        }
        'h', 'l' -> if (getArg0(0) == 4) insertMode = b == 'h'.code
        'm' -> selectGraphicRendition()
        'r' -> {
            topMargin = maxOf(0, minOf(getArg0(1) - 1, rows - 2))
            bottomMargin = maxOf(topMargin + 2, minOf(getArg1(rows), rows))
            setCursorPosition(0, 0)
        }
        's' -> if (isDecset(TerminalEmulator.DECSET_LEFTRIGHT_MARGIN)) {
            leftMargin = minOf(getArg0(1) - 1, columns - 2)
            rightMargin = maxOf(leftMargin + 1, minOf(getArg1(columns), columns))
            setCursorPosition(0, 0)
        } else {
            saveCursor()
        }
        'u' -> restoreCursor()
        ' ' -> continueSequence(ESC_CSI_ARGS_SPACE)
        'c', 'n', 't', 'q', 'p' -> Unit
        else -> parseArg(b)
    }
}

internal fun TerminalEmulator.doCsiQuestionMark(b: Int) {
    when (b.toChar()) {
        'J', 'K' -> {
            aboutToAutoWrap = false
            val justRow = b == 'K'.code
            val (startCol, startRow, endCol, endRow) = when (getArg0(0)) {
                0 -> intArrayOf(cursorCol, cursorRow, columns, if (justRow) cursorRow + 1 else rows)
                1 -> intArrayOf(0, if (justRow) cursorRow else 0, cursorCol + 1, cursorRow + 1)
                2 -> intArrayOf(0, if (justRow) cursorRow else 0, columns, if (justRow) cursorRow + 1 else rows)
                else -> return
            }
            val s = style()
            for (row in startRow until endRow) for (col in startCol until endCol) {
                if (TextStyle.effect(screen.styleAt(row, col)) and TextStyle.PROTECTED == 0) screen.setChar(col, row, ' '.code, s)
            }
        }
        'h', 'l' -> {
            if (argIndex >= args.size) argIndex = args.size - 1
            for (i in 0..argIndex) doDecSetOrReset(b == 'h'.code, args[i])
        }
        'r', 's' -> {
            if (argIndex >= args.size) argIndex = args.size - 1
            for (i in 0..argIndex) {
                val internalBit = mapDecSetBit(args[i])
                if (internalBit == -1) continue
                if (b == 's'.code) savedDecsetFlags = savedDecsetFlags or internalBit
                else doDecSetOrReset(savedDecsetFlags and internalBit != 0, args[i])
            }
        }
        '$' -> continueSequence(ESC_CSI_IGNORED)
        'n', 'u', 'p' -> Unit
        else -> parseArg(b)
    }
}

internal fun mapDecSetBit(decsetBit: Int): Int = when (decsetBit) {
    1 -> TerminalEmulator.DECSET_APPLICATION_CURSOR_KEYS
    5 -> TerminalEmulator.DECSET_REVERSE_VIDEO
    6 -> TerminalEmulator.DECSET_ORIGIN_MODE
    7 -> TerminalEmulator.DECSET_AUTOWRAP
    25 -> TerminalEmulator.DECSET_CURSOR_ENABLED
    66 -> TerminalEmulator.DECSET_APPLICATION_KEYPAD
    69 -> TerminalEmulator.DECSET_LEFTRIGHT_MARGIN
    1000 -> TerminalEmulator.DECSET_MOUSE_PRESS_RELEASE
    1002 -> TerminalEmulator.DECSET_MOUSE_BUTTON_EVENT
    1004 -> TerminalEmulator.DECSET_FOCUS_EVENTS
    1006 -> TerminalEmulator.DECSET_MOUSE_SGR
    2004 -> TerminalEmulator.DECSET_BRACKETED_PASTE
    else -> -1
}

internal fun TerminalEmulator.doDecSetOrReset(setting: Boolean, externalBit: Int) {
    val internalBit = mapDecSetBit(externalBit)
    if (internalBit != -1) {
        setDecset(internalBit, setting)
        if (internalBit == TerminalEmulator.DECSET_REVERSE_VIDEO) damage.markFull()
    }
    when (externalBit) {
        3 -> {
            leftMargin = 0
            topMargin = 0
            bottomMargin = rows
            rightMargin = columns
            setDecset(TerminalEmulator.DECSET_LEFTRIGHT_MARGIN, false)
            blockClear(0, 0, columns, rows)
            setCursorRowCol(0, 0)
        }
        6 -> if (setting) setCursorPosition(0, 0)
        69 -> if (!setting) {
            leftMargin = 0
            rightMargin = columns
        }
        1048 -> if (setting) saveCursor() else restoreCursor()
        47, 1047, 1049 -> switchScreen(setting)
        else -> Unit
    }
}

private fun TerminalEmulator.switchScreen(setting: Boolean) {
    val newScreen = if (setting) altBuffer else mainBuffer
    if (newScreen === screen) return
    val resized = !(newScreen.columns == columns && newScreen.screenRows == rows)
    if (setting) saveCursor()
    screen = newScreen
    if (!setting) {
        val col = savedMain.col
        val row = savedMain.row
        restoreCursor()
        if (resized) {
            cursorCol = col
            cursorRow = row
        }
    }
    if (resized) {
        val cursor = intArrayOf(cursorCol, cursorRow)
        val total = if (setting) rows else mainBuffer.totalRows
        screen.resize(columns, rows, total, cursor, style(), setting)
        cursorCol = cursor[0].coerceIn(0, columns - 1)
        cursorRow = cursor[1].coerceIn(0, rows - 1)
    }
    if (setting) newScreen.blockSet(0, 0, columns, rows, ' '.code, style())
    damage.markFull()
}

internal fun TerminalEmulator.parseArg(b: Int) {
    when {
        b in '0'.code..'9'.code -> {
            if (argIndex < args.size) {
                val old = args[argIndex]
                val digit = b - '0'.code
                args[argIndex] = minOf(if (old >= 0) old * 10 + digit else digit, 9999)
            }
            continueSequence(escapeState)
        }
        b == ';'.code || b == ':'.code -> {
            if (argIndex + 1 < args.size) {
                argIndex++
                if (b == ':'.code) argsSubParams = argsSubParams or (1 shl argIndex)
            }
            continueSequence(escapeState)
        }
        b in 0x20..0x2F || b in 0x3C..0x3F -> continueSequence(ESC_CSI_IGNORED)
        else -> Unit
    }
}

internal fun TerminalEmulator.getArg0(default: Int): Int = getArg(0, default, true)

internal fun TerminalEmulator.getArg1(default: Int): Int = getArg(1, default, true)

internal fun TerminalEmulator.getArg(index: Int, default: Int, treatZeroAsDefault: Boolean): Int {
    val r = args[index]
    return if (r < 0 || (r == 0 && treatZeroAsDefault)) default else r
}

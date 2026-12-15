package dev.ccm.orrery.remote.feature.terminal.engine

class TerminalEmulator(columns: Int, rows: Int, transcriptRows: Int = DEFAULT_TRANSCRIPT_ROWS, private val anchorOnGrow: Boolean = true) {
    val damage = DamageTracker(rows)
    val mainBuffer = TerminalBuffer(columns, transcriptRows.coerceIn(MIN_TRANSCRIPT_ROWS, MAX_TRANSCRIPT_ROWS), rows, damage)
    val altBuffer = TerminalBuffer(columns, rows, rows, damage)
    var screen: TerminalBuffer = mainBuffer
        internal set
    var rows: Int = rows
        internal set
    var columns: Int = columns
        internal set
    var cursorRow: Int = 0
        internal set
    var cursorCol: Int = 0
        internal set
    var cursorStyle: Int = CURSOR_BLOCK
        internal set
    var title: String? = null
        internal set
    var scrollCounter: Int = 0
        internal set
    var bytesProcessed: Long = 0
        private set

    internal var escapeState = ESC_NONE
    internal var continueSequence = false
    internal val args = IntArray(MAX_ESCAPE_PARAMETERS)
    internal var argIndex = 0
    internal var argsSubParams = 0
    internal val oscArgs = StringBuilder()
    internal var stringIsOsc = false
    internal val savedMain = SavedScreenState()
    internal val savedAlt = SavedScreenState()
    internal var useLineDrawingG0 = false
    internal var useLineDrawingG1 = false
    internal var useLineDrawingUsesG0 = true
    internal var decsetFlags = 0
    internal var savedDecsetFlags = 0
    internal var insertMode = false
    internal var tabStop = BooleanArray(columns)
    internal var topMargin = 0
    internal var bottomMargin = rows
    internal var leftMargin = 0
    internal var rightMargin = columns
    internal var aboutToAutoWrap = false
    internal var foreColor = TextStyle.COLOR_INDEX_FOREGROUND
    internal var backColor = TextStyle.COLOR_INDEX_BACKGROUND
    internal var effect = 0
    internal var lastEmittedCodePoint = -1
    private var utf8ToFollow = 0
    private var utf8Index = 0
    private val utf8Buffer = IntArray(4)

    init {
        reset()
    }

    val isAlternateBufferActive: Boolean get() = screen === altBuffer
    val isCursorEnabled: Boolean get() = isDecset(DECSET_CURSOR_ENABLED)
    val isBracketedPaste: Boolean get() = isDecset(DECSET_BRACKETED_PASTE)
    val isAutoWrap: Boolean get() = isDecset(DECSET_AUTOWRAP)
    val isReverseVideo: Boolean get() = isDecset(DECSET_REVERSE_VIDEO)
    val isApplicationCursorKeys: Boolean get() = isDecset(DECSET_APPLICATION_CURSOR_KEYS)

    fun append(buffer: ByteArray, offset: Int = 0, length: Int = buffer.size) {
        var i = offset
        val end = offset + length
        while (i < end) {
            val b = buffer[i].toInt() and 0xff
            if (b in 0x20..0x7e && escapeState == ESC_NONE && utf8ToFollow == 0) {
                i = emitAsciiRun(buffer, i, end)
            } else {
                processByte(b)
                i++
            }
        }
        bytesProcessed += length
    }

    private fun emitAsciiRun(buffer: ByteArray, start: Int, end: Int): Int {
        if (insertMode || (if (useLineDrawingUsesG0) useLineDrawingG0 else useLineDrawingG1)) {
            processCodePoint(buffer[start].toInt())
            return start + 1
        }
        val st = style()
        var i = start
        var rowIndex = cursorRow
        var row = screen.row(rowIndex)
        damage.markRow(rowIndex)
        while (i < end) {
            val b = buffer[i].toInt()
            if (b < 0x20 || b > 0x7e) break
            if (cursorCol >= rightMargin - 1) {
                emitCodePoint(b)
                rowIndex = cursorRow
                row = screen.row(rowIndex)
                damage.markRow(rowIndex)
            } else {
                row.setAscii(cursorCol, b, st)
                cursorCol++
                aboutToAutoWrap = false
                lastEmittedCodePoint = b
            }
            i++
        }
        return i
    }

    fun resize(newColumns: Int, newRows: Int) {
        if (newColumns == columns && newRows == rows) return
        if (newColumns != columns) {
            tabStop = BooleanArray(newColumns)
        }
        val cursor = intArrayOf(cursorCol, cursorRow)
        val total = if (screen === altBuffer) newRows else mainBuffer.totalRows
        screen.resize(newColumns, newRows, total, cursor, style(), screen === altBuffer, anchorOnGrow)
        cursorCol = cursor[0]
        cursorRow = cursor[1]
        columns = newColumns
        rows = newRows
        topMargin = 0
        bottomMargin = rows
        leftMargin = 0
        rightMargin = columns
        setDefaultTabStops()
        cursorRow = cursorRow.coerceIn(0, rows - 1)
        cursorCol = cursorCol.coerceIn(0, columns - 1)
        damage.markFull()
    }

    private fun processByte(b: Int) {
        if (utf8ToFollow > 0) {
            if ((b and 0xC0) == 0x80) {
                utf8Buffer[utf8Index++] = b
                if (--utf8ToFollow == 0) {
                    val mask = when (utf8Index) { 2 -> 0x1F; 3 -> 0x0F; else -> 0x07 }
                    var cp = utf8Buffer[0] and mask
                    for (i in 1 until utf8Index) cp = (cp shl 6) or (utf8Buffer[i] and 0x3F)
                    if ((cp <= 0x7F && utf8Index > 1) || (cp < 0x7FF && utf8Index > 2) || (cp < 0xFFFF && utf8Index > 3)) cp = REPLACEMENT_CHAR
                    utf8Index = 0
                    utf8ToFollow = 0
                    if (cp !in 0x80..0x9F) {
                        val type = Character.getType(cp)
                        if (type == Character.UNASSIGNED.toInt() || type == Character.SURROGATE.toInt()) cp = REPLACEMENT_CHAR
                        processCodePoint(cp)
                    }
                }
            } else {
                utf8Index = 0
                utf8ToFollow = 0
                emitCodePoint(REPLACEMENT_CHAR)
                processByte(b)
            }
            return
        }
        when {
            b and 0x80 == 0 -> {
                processCodePoint(b)
                return
            }
            b and 0xE0 == 0xC0 -> utf8ToFollow = 1
            b and 0xF0 == 0xE0 -> utf8ToFollow = 2
            b and 0xF8 == 0xF0 -> utf8ToFollow = 3
            else -> {
                processCodePoint(REPLACEMENT_CHAR)
                return
            }
        }
        utf8Buffer[utf8Index++] = b
    }

    fun processCodePoint(b: Int) {
        if (escapeState == ESC_STRING) {
            receiveString(b)
            return
        }
        if (escapeState == ESC_STRING_ESC) {
            escapeState = if (b == '\\'.code) ESC_NONE else ESC_STRING
            if (escapeState == ESC_NONE) finishString()
            return
        }
        when (b) {
            0 -> Unit
            7 -> Unit
            8 -> if (leftMargin == cursorCol) {
                val previousRow = cursorRow - 1
                if (previousRow >= 0 && screen.getLineWrap(previousRow)) {
                    screen.clearLineWrap(previousRow)
                    setCursorRowCol(previousRow, rightMargin - 1)
                }
            } else {
                moveCursorCol(cursorCol - 1)
            }
            9 -> cursorCol = nextTabStop(1)
            10, 11, 12 -> doLinefeed()
            13 -> moveCursorCol(leftMargin)
            14 -> useLineDrawingUsesG0 = false
            15 -> useLineDrawingUsesG0 = true
            24, 26 -> if (escapeState != ESC_NONE) {
                escapeState = ESC_NONE
                emitCodePoint(127)
            }
            27 -> startEscapeSequence()
            else -> {
                continueSequence = false
                when (escapeState) {
                    ESC_NONE -> if (b >= 32) emitCodePoint(b)
                    ESC -> doEsc(b)
                    ESC_POUND -> if (b == '8'.code) screen.blockSet(0, 0, columns, rows, 'E'.code, style())
                    ESC_SELECT_LEFT_PAREN -> useLineDrawingG0 = b == '0'.code
                    ESC_SELECT_RIGHT_PAREN -> useLineDrawingG1 = b == '0'.code
                    ESC_CSI -> doCsi(b)
                    ESC_CSI_QUESTIONMARK -> doCsiQuestionMark(b)
                    ESC_CSI_BIGGERTHAN, ESC_CSI_IGNORED -> doCsiIgnored(b)
                    ESC_CSI_ARGS_SPACE -> {
                        if (b == 'q'.code) cursorStyle = when (getArg0(0)) { 3, 4 -> CURSOR_UNDERLINE; 5, 6 -> CURSOR_BAR; else -> CURSOR_BLOCK }
                    }
                    ESC_CSI_EXCLAMATION -> if (b == 'p'.code) reset()
                    ESC_PERCENT -> Unit
                    else -> Unit
                }
                if (!continueSequence) escapeState = ESC_NONE
            }
        }
    }

    internal fun emitCodePoint(input: Int) {
        lastEmittedCodePoint = input
        val codePoint = if (if (useLineDrawingUsesG0) useLineDrawingG0 else useLineDrawingG1) LineDrawing.map(input) else input
        val autoWrap = isDecset(DECSET_AUTOWRAP)
        val displayWidth = WcWidth.width(codePoint)
        val cursorInLastColumn = cursorCol == rightMargin - 1
        if (autoWrap) {
            if (cursorInLastColumn && ((aboutToAutoWrap && displayWidth == 1) || displayWidth == 2)) {
                screen.setLineWrap(cursorRow)
                cursorCol = leftMargin
                if (cursorRow + 1 < bottomMargin) cursorRow++ else scrollDownOneLine()
            }
        } else if (cursorInLastColumn && displayWidth == 2) {
            return
        }
        if (insertMode && displayWidth > 0) {
            val destCol = cursorCol + displayWidth
            if (destCol < rightMargin) screen.blockCopy(cursorCol, cursorRow, rightMargin - destCol, 1, destCol, cursorRow)
        }
        val offset = if (displayWidth <= 0 && cursorCol > 0 && !aboutToAutoWrap) 1 else 0
        val column = maxOf(0, cursorCol - offset)
        screen.setChar(column, cursorRow, codePoint, style())
        if (autoWrap && displayWidth > 0) aboutToAutoWrap = cursorCol == rightMargin - displayWidth
        cursorCol = minOf(cursorCol + displayWidth, rightMargin - 1)
    }

    internal fun style(): Long = TextStyle.encode(foreColor, backColor, effect)

    internal fun isDecset(bit: Int): Boolean = decsetFlags and bit != 0

    internal fun setDecset(bit: Int, set: Boolean) {
        decsetFlags = if (set) decsetFlags or bit else decsetFlags and bit.inv()
    }

    internal fun doLinefeed() {
        val below = cursorRow >= bottomMargin
        var newRow = cursorRow + 1
        if (below) {
            if (cursorRow != rows - 1) moveCursorRow(newRow)
        } else {
            if (newRow == bottomMargin) {
                scrollDownOneLine()
                newRow = bottomMargin - 1
            }
            moveCursorRow(newRow)
        }
    }

    internal fun scrollDownOneLine() {
        scrollCounter++
        val s = style()
        if (leftMargin != 0 || rightMargin != columns || topMargin != 0) {
            screen.blockCopy(leftMargin, topMargin + 1, rightMargin - leftMargin, bottomMargin - topMargin - 1, leftMargin, topMargin)
            screen.blockSet(leftMargin, bottomMargin - 1, rightMargin - leftMargin, 1, ' '.code, s)
        } else {
            screen.scrollDownOneLine(topMargin, bottomMargin, s)
        }
    }

    internal fun startEscapeSequence() {
        escapeState = ESC
        argIndex = 0
        args.fill(-1)
        argsSubParams = 0
    }

    internal fun continueSequence(state: Int) {
        escapeState = state
        continueSequence = true
    }

    internal fun blockClear(sx: Int, sy: Int, w: Int, h: Int = 1) {
        screen.blockSet(sx, sy, w, h, ' '.code, style())
    }

    internal fun moveCursorRow(row: Int) {
        cursorRow = row
        aboutToAutoWrap = false
    }

    internal fun moveCursorCol(col: Int) {
        cursorCol = col
        aboutToAutoWrap = false
    }

    internal fun setCursorRowCol(row: Int, col: Int) {
        cursorRow = maxOf(0, minOf(row, rows - 1))
        cursorCol = maxOf(0, minOf(col, columns - 1))
        aboutToAutoWrap = false
    }

    internal fun setDefaultTabStops() {
        for (i in tabStop.indices) tabStop[i] = (i and 7) == 0 && i != 0
    }

    fun reset() {
        argIndex = 0
        continueSequence = false
        escapeState = ESC_NONE
        insertMode = false
        topMargin = 0
        leftMargin = 0
        bottomMargin = rows
        rightMargin = columns
        aboutToAutoWrap = false
        foreColor = TextStyle.COLOR_INDEX_FOREGROUND
        backColor = TextStyle.COLOR_INDEX_BACKGROUND
        effect = 0
        savedMain.reset()
        savedAlt.reset()
        setDefaultTabStops()
        useLineDrawingG0 = false
        useLineDrawingG1 = false
        useLineDrawingUsesG0 = true
        decsetFlags = 0
        setDecset(DECSET_AUTOWRAP, true)
        setDecset(DECSET_CURSOR_ENABLED, true)
        savedDecsetFlags = decsetFlags
        savedMain.decFlags = decsetFlags
        savedAlt.decFlags = decsetFlags
        utf8Index = 0
        utf8ToFollow = 0
        cursorStyle = CURSOR_BLOCK
        damage.markFull()
    }

    companion object {
        const val DEFAULT_TRANSCRIPT_ROWS = 2000
        const val MIN_TRANSCRIPT_ROWS = 100
        const val MAX_TRANSCRIPT_ROWS = 50000
        const val CURSOR_BLOCK = 0
        const val CURSOR_UNDERLINE = 1
        const val CURSOR_BAR = 2
        internal const val REPLACEMENT_CHAR = 0xFFFD
        internal const val MAX_ESCAPE_PARAMETERS = 32
        internal const val MAX_OSC_LENGTH = 4096
        internal const val ESC_NONE = 0
        internal const val ESC = 1
        internal const val ESC_POUND = 2
        internal const val ESC_SELECT_LEFT_PAREN = 3
        internal const val ESC_SELECT_RIGHT_PAREN = 4
        internal const val ESC_CSI = 6
        internal const val ESC_CSI_QUESTIONMARK = 7
        internal const val ESC_CSI_IGNORED = 8
        internal const val ESC_CSI_BIGGERTHAN = 9
        internal const val ESC_CSI_ARGS_SPACE = 10
        internal const val ESC_CSI_EXCLAMATION = 11
        internal const val ESC_PERCENT = 12
        internal const val ESC_STRING = 13
        internal const val ESC_STRING_ESC = 14
        internal const val DECSET_APPLICATION_CURSOR_KEYS = 1
        internal const val DECSET_REVERSE_VIDEO = 1 shl 1
        internal const val DECSET_ORIGIN_MODE = 1 shl 2
        internal const val DECSET_AUTOWRAP = 1 shl 3
        internal const val DECSET_CURSOR_ENABLED = 1 shl 4
        internal const val DECSET_APPLICATION_KEYPAD = 1 shl 5
        internal const val DECSET_MOUSE_PRESS_RELEASE = 1 shl 6
        internal const val DECSET_MOUSE_BUTTON_EVENT = 1 shl 7
        internal const val DECSET_FOCUS_EVENTS = 1 shl 8
        internal const val DECSET_MOUSE_SGR = 1 shl 9
        internal const val DECSET_BRACKETED_PASTE = 1 shl 10
        internal const val DECSET_LEFTRIGHT_MARGIN = 1 shl 11
    }
}

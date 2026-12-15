package dev.ccm.orrery.remote.feature.terminal.engine

class TerminalBuffer(columns: Int, totalRows: Int, screenRows: Int, val damage: DamageTracker) {
    internal var lines: Array<TerminalRow?> = arrayOfNulls(totalRows)
    var totalRows: Int = totalRows
        private set
    var screenRows: Int = screenRows
        private set
    var columns: Int = columns
        private set
    var activeTranscriptRows: Int = 0
        private set
    private var screenFirstRow = 0

    init {
        blockSet(0, 0, columns, screenRows, ' '.code, TextStyle.NORMAL)
    }

    val activeRows: Int get() = activeTranscriptRows + screenRows

    fun externalToInternalRow(externalRow: Int): Int {
        require(externalRow >= -activeTranscriptRows && externalRow <= screenRows) {
            "extRow=$externalRow screenRows=$screenRows transcript=$activeTranscriptRows"
        }
        val internal = screenFirstRow + externalRow
        return if (internal < 0) totalRows + internal else internal % totalRows
    }

    fun row(externalRow: Int): TerminalRow = allocateFullLineIfNecessary(externalToInternalRow(externalRow))

    fun setLineWrap(row: Int) {
        row(row).lineWrap = true
    }

    fun getLineWrap(row: Int): Boolean = row(row).lineWrap

    fun clearLineWrap(row: Int) {
        row(row).lineWrap = false
    }

    fun rowText(externalRow: Int): String {
        val r = row(externalRow)
        var end = r.spaceUsed
        while (end > 0 && r.text[end - 1] == ' ') end--
        return String(r.text, 0, end)
    }

    fun getSelectedText(selX1: Int, selY1In: Int, selX2: Int, selY2In: Int, joinBackLines: Boolean = true): String {
        val builder = StringBuilder()
        val selY1 = maxOf(selY1In, -activeTranscriptRows)
        val selY2 = minOf(selY2In, screenRows - 1)
        for (row in selY1..selY2) {
            val x1 = if (row == selY1) selX1 else 0
            val x2 = if (row == selY2) minOf(selX2 + 1, columns) else columns
            val line = row(row)
            val x1Index = line.findStartOfColumn(x1)
            var x2Index = if (x2 < columns) line.findStartOfColumn(x2) else line.spaceUsed
            if (x2Index == x1Index) x2Index = line.findStartOfColumn(minOf(x2 + 1, columns))
            var last = -1
            val wrap = line.lineWrap
            if (wrap && x2 == columns) {
                last = x2Index - 1
            } else {
                for (i in x1Index until x2Index) if (line.text[i] != ' ') last = i
            }
            val len = last - x1Index + 1
            if (last != -1 && len > 0) builder.appendRange(line.text, x1Index, x1Index + len)
            if ((!joinBackLines || !wrap) && row < selY2 && row < screenRows - 1) builder.append('\n')
        }
        return builder.toString()
    }

    fun transcriptText(): String = getSelectedText(0, -activeTranscriptRows, columns, screenRows).trim()

    private fun blockCopyLinesDown(srcInternal: Int, len: Int) {
        if (len == 0) return
        val start = len - 1
        val overwritten = lines[(srcInternal + start + 1) % totalRows]
        for (i in start downTo 0) lines[(srcInternal + i + 1) % totalRows] = lines[(srcInternal + i) % totalRows]
        lines[srcInternal % totalRows] = overwritten
    }

    fun scrollDownOneLine(topMargin: Int, bottomMargin: Int, style: Long) {
        require(topMargin <= bottomMargin - 1 && topMargin >= 0 && bottomMargin <= screenRows)
        blockCopyLinesDown(screenFirstRow, topMargin)
        blockCopyLinesDown(externalToInternalRow(bottomMargin), screenRows - bottomMargin)
        screenFirstRow = (screenFirstRow + 1) % totalRows
        if (activeTranscriptRows < totalRows - screenRows) activeTranscriptRows++
        val blankRow = externalToInternalRow(bottomMargin - 1)
        val existing = lines[blankRow]
        if (existing == null) lines[blankRow] = TerminalRow(columns, style) else existing.clear(style)
        damage.markScroll()
        damage.markRow(bottomMargin - 1)
    }

    fun blockCopy(sx: Int, sy: Int, w: Int, h: Int, dx: Int, dy: Int) {
        if (w == 0) return
        require(sx >= 0 && sx + w <= columns && sy >= 0 && sy + h <= screenRows && dx >= 0 && dx + w <= columns && dy >= 0 && dy + h <= screenRows)
        val copyingUp = sy > dy
        for (y in 0 until h) {
            val y2 = if (copyingUp) y else h - (y + 1)
            val source = allocateFullLineIfNecessary(externalToInternalRow(sy + y2))
            allocateFullLineIfNecessary(externalToInternalRow(dy + y2)).copyInterval(source, sx, sx + w, dx)
            damage.markRow(dy + y2)
        }
    }

    fun blockSet(sx: Int, sy: Int, w: Int, h: Int, value: Int, style: Long) {
        require(sx >= 0 && sx + w <= columns && sy >= 0 && sy + h <= screenRows) { "blockSet($sx,$sy,$w,$h)" }
        for (y in 0 until h) {
            val internal = externalToInternalRow(sy + y)
            val line = allocateFullLineIfNecessary(internal)
            if (sx == 0 && w == columns && value == ' '.code) {
                line.clear(style)
            } else {
                for (x in 0 until w) line.setChar(sx + x, value, style)
                if (sx + w == columns && value == ' '.code) line.lineWrap = false
            }
            damage.markRow(sy + y)
        }
    }

    fun allocateFullLineIfNecessary(row: Int): TerminalRow =
        lines[row] ?: TerminalRow(columns, 0).also { lines[row] = it }

    fun setChar(column: Int, row: Int, codePoint: Int, style: Long) {
        require(row in 0 until screenRows && column in 0 until columns) { "setChar row=$row col=$column" }
        allocateFullLineIfNecessary(externalToInternalRow(row)).setChar(column, codePoint, style)
        damage.markRow(row)
    }

    fun styleAt(externalRow: Int, column: Int): Long = row(externalRow).style(column)

    fun clearTranscript() {
        if (screenFirstRow < activeTranscriptRows) {
            lines.fill(null, totalRows + screenFirstRow - activeTranscriptRows, totalRows)
            lines.fill(null, 0, screenFirstRow)
        } else {
            lines.fill(null, screenFirstRow - activeTranscriptRows, screenFirstRow)
        }
        activeTranscriptRows = 0
        damage.markFull()
    }

    fun resize(newColumns: Int, newRows: Int, newTotalRows: Int, cursor: IntArray, currentStyle: Long, altScreen: Boolean, anchorOnGrow: Boolean = false) {
        BufferReflow.resize(this, newColumns, newRows, newTotalRows, cursor, currentStyle, altScreen, anchorOnGrow)
        damage.resize(screenRows)
    }

    internal fun applyAnchoredGrow(newRows: Int, newTotalRows: Int, currentStyle: Long) {
        val grow = newRows - screenRows
        for (i in 0 until grow) allocateFullLineIfNecessary((screenFirstRow + screenRows + i) % totalRows).clear(currentStyle)
        activeTranscriptRows = minOf(activeTranscriptRows, newTotalRows - newRows)
        totalRows = newTotalRows
        screenRows = newRows
    }

    internal fun applyFastResize(newRows: Int, newTotalRows: Int, cursor: IntArray, currentStyle: Long, altScreen: Boolean) {
        var shift = screenRows - newRows
        if (shift > 0 && shift < screenRows) {
            for (i in screenRows - 1 downTo 1) {
                if (cursor[1] >= i) break
                val r = externalToInternalRow(i)
                val line = lines[r]
                if (line == null || line.isBlank()) {
                    if (--shift == 0) break
                }
            }
        } else if (shift < 0) {
            val actual = maxOf(shift, -activeTranscriptRows)
            if (shift != actual) {
                for (i in 0 until actual - shift) allocateFullLineIfNecessary((screenFirstRow + screenRows + i) % totalRows).clear(currentStyle)
                shift = actual
            }
        }
        screenFirstRow += shift
        screenFirstRow = if (screenFirstRow < 0) screenFirstRow + totalRows else screenFirstRow % totalRows
        totalRows = newTotalRows
        activeTranscriptRows = if (altScreen) 0 else maxOf(0, activeTranscriptRows + shift)
        cursor[1] -= shift
        screenRows = newRows
    }

    internal fun resetGeometry(newColumns: Int, newRows: Int, newTotalRows: Int, style: Long): Array<TerminalRow?> {
        val old = lines
        lines = Array(newTotalRows) { TerminalRow(newColumns, style) }
        totalRows = newTotalRows
        screenRows = newRows
        activeTranscriptRows = 0
        screenFirstRow = 0
        columns = newColumns
        return old
    }

    internal data class OldGeometry(val transcript: Int, val firstRow: Int, val screenRows: Int, val totalRows: Int)

    internal fun geometry(): OldGeometry = OldGeometry(activeTranscriptRows, screenFirstRow, screenRows, totalRows)
}

package dev.ccm.orrery.remote.feature.terminal.engine

internal object BufferReflow {
    fun resize(buffer: TerminalBuffer, newColumns: Int, newRows: Int, newTotalRows: Int, cursor: IntArray, currentStyle: Long, altScreen: Boolean, anchorOnGrow: Boolean = false) {
        if (anchorOnGrow && !altScreen && newColumns == buffer.columns && newRows > buffer.screenRows && newRows <= buffer.totalRows && newTotalRows == buffer.totalRows) {
            buffer.applyAnchoredGrow(newRows, newTotalRows, currentStyle)
        } else if (newColumns == buffer.columns && newRows <= buffer.totalRows) {
            buffer.applyFastResize(newRows, newTotalRows, cursor, currentStyle, altScreen)
        } else {
            reflow(buffer, newColumns, newRows, newTotalRows, cursor, currentStyle)
        }
        if (cursor[0] < 0 || cursor[1] < 0) {
            cursor[0] = 0
            cursor[1] = 0
        }
    }

    private fun reflow(buffer: TerminalBuffer, newColumns: Int, newRows: Int, newTotalRows: Int, cursor: IntArray, currentStyle: Long) {
        val old = buffer.geometry()
        val oldLines = buffer.resetGeometry(newColumns, newRows, newTotalRows, currentStyle)
        var newCursorRow = -1
        var newCursorColumn = -1
        val oldCursorRow = cursor[1]
        val oldCursorColumn = cursor[0]
        var newCursorPlaced = false
        var outRow = 0
        var outCol = 0
        var skippedBlankLines = 0
        for (externalOldRow in -old.transcript until old.screenRows) {
            var internalOldRow = old.firstRow + externalOldRow
            internalOldRow = if (internalOldRow < 0) old.totalRows + internalOldRow else internalOldRow % old.totalRows
            val oldLine = oldLines[internalOldRow]
            val cursorAtThisRow = externalOldRow == oldCursorRow
            if (oldLine == null || (!(!newCursorPlaced && cursorAtThisRow) && oldLine.isBlank())) {
                skippedBlankLines++
                continue
            } else if (skippedBlankLines > 0) {
                repeat(skippedBlankLines) {
                    if (outRow == newRows - 1) buffer.scrollDownOneLine(0, newRows, currentStyle) else outRow++
                    outCol = 0
                }
                skippedBlankLines = 0
            }
            var lastNonSpaceIndex = 0
            var justToCursor = false
            if (cursorAtThisRow || oldLine.lineWrap) {
                lastNonSpaceIndex = oldLine.spaceUsed
                if (cursorAtThisRow) justToCursor = true
            } else {
                for (i in 0 until oldLine.spaceUsed) if (oldLine.text[i] != ' ') lastNonSpaceIndex = i + 1
            }
            var currentOldCol = 0
            var styleAtCol = 0L
            var i = 0
            while (i < lastNonSpaceIndex) {
                val c = oldLine.text[i]
                val codePoint = if (Character.isHighSurrogate(c)) Character.toCodePoint(c, oldLine.text[++i]) else c.code
                val displayWidth = WcWidth.width(codePoint)
                if (displayWidth > 0) styleAtCol = oldLine.style(currentOldCol)
                if (outCol + displayWidth > newColumns) {
                    buffer.setLineWrap(outRow)
                    if (outRow == newRows - 1) {
                        if (newCursorPlaced) newCursorRow--
                        buffer.scrollDownOneLine(0, newRows, currentStyle)
                    } else {
                        outRow++
                    }
                    outCol = 0
                }
                val offset = if (displayWidth <= 0 && outCol > 0) 1 else 0
                buffer.setChar(outCol - offset, outRow, codePoint, styleAtCol)
                if (displayWidth > 0) {
                    if (oldCursorRow == externalOldRow && oldCursorColumn == currentOldCol) {
                        newCursorColumn = outCol
                        newCursorRow = outRow
                        newCursorPlaced = true
                    }
                    currentOldCol += displayWidth
                    outCol += displayWidth
                    if (justToCursor && newCursorPlaced) break
                }
                i++
            }
            if (externalOldRow != old.screenRows - 1 && !oldLine.lineWrap) {
                if (outRow == newRows - 1) {
                    if (newCursorPlaced) newCursorRow--
                    buffer.scrollDownOneLine(0, newRows, currentStyle)
                } else {
                    outRow++
                }
                outCol = 0
            }
        }
        cursor[0] = newCursorColumn
        cursor[1] = newCursorRow
    }
}

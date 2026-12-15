package dev.ccm.orrery.remote.feature.terminal.engine

class TerminalRow(private val columns: Int, style: Long) : RowCells {
    final override var text: CharArray = CharArray((SPARE_CAPACITY_FACTOR * columns).toInt())
        private set
    final override var spaceUsed: Int = 0
        private set
    override var lineWrap: Boolean = false
        set(value) {
            if (field != value) version++
            field = value
        }
    override val styles: LongArray = LongArray(columns)
    var hasNonOneWidthOrSurrogateChars: Boolean = false
        private set
    final override var version: Int = 0
        private set
    private var cacheCol = 0
    private var cacheIdx = 0

    init {
        clear(style)
    }

    fun touch() {
        version++
    }

    fun clear(style: Long) {
        text.fill(' ')
        styles.fill(style)
        spaceUsed = columns
        hasNonOneWidthOrSurrogateChars = false
        lineWrap = false
        cacheCol = 0
        cacheIdx = 0
        version++
    }

    fun style(column: Int): Long = styles[column]

    fun isBlank(): Boolean {
        for (i in 0 until spaceUsed) if (text[i] != ' ') return false
        return true
    }

    fun copyInterval(line: TerminalRow, sourceX1: Int, sourceX2: Int, destinationX: Int) {
        hasNonOneWidthOrSurrogateChars = hasNonOneWidthOrSurrogateChars or line.hasNonOneWidthOrSurrogateChars
        val x1 = line.findStartOfColumn(sourceX1)
        val x2 = line.findStartOfColumn(sourceX2)
        var fromSecondHalf = sourceX1 > 0 && line.wideCharStartingAt(sourceX1 - 1)
        val source = if (this === line) line.text.copyOf() else line.text
        var latestWidth = 0
        var srcCol = sourceX1
        var dstCol = destinationX
        var i = x1
        while (i < x2) {
            val c = source[i]
            var codePoint = if (Character.isHighSurrogate(c)) Character.toCodePoint(c, source[++i]) else c.code
            if (fromSecondHalf) {
                codePoint = ' '.code
                fromSecondHalf = false
            }
            val w = WcWidth.width(codePoint)
            if (w > 0) {
                dstCol += latestWidth
                srcCol += latestWidth
                latestWidth = w
            }
            setChar(dstCol, codePoint, line.style(srcCol))
            i++
        }
    }

    fun findStartOfColumn(column: Int): Int {
        if (column == columns) return spaceUsed
        val fromCache = cacheCol in 1..column
        if (fromCache && cacheCol == column) return cacheIdx
        var currentColumn = if (fromCache) cacheCol else 0
        var currentCharIndex = if (fromCache) cacheIdx else 0
        while (true) {
            var newCharIndex = currentCharIndex
            val c = text[newCharIndex++]
            val codePoint = if (Character.isHighSurrogate(c)) Character.toCodePoint(c, text[newCharIndex++]) else c.code
            val w = WcWidth.width(codePoint)
            if (w > 0) {
                currentColumn += w
                if (currentColumn == column) {
                    while (newCharIndex < spaceUsed) {
                        if (Character.isHighSurrogate(text[newCharIndex])) {
                            if (WcWidth.width(Character.toCodePoint(text[newCharIndex], text[newCharIndex + 1])) <= 0) newCharIndex += 2 else break
                        } else if (WcWidth.width(text[newCharIndex].code) <= 0) {
                            newCharIndex++
                        } else {
                            break
                        }
                    }
                    return newCharIndex
                } else if (currentColumn > column) {
                    return currentCharIndex
                }
            }
            currentCharIndex = newCharIndex
        }
    }

    fun wideCharStartingAt(column: Int): Boolean {
        val fromCache = cacheCol in 1..column
        var i = if (fromCache) cacheIdx else 0
        var currentColumn = if (fromCache) cacheCol else 0
        while (i < spaceUsed) {
            val c = text[i++]
            val codePoint = if (Character.isHighSurrogate(c)) Character.toCodePoint(c, text[i++]) else c.code
            val w = WcWidth.width(codePoint)
            if (w > 0) {
                if (currentColumn == column && w == 2) return true
                currentColumn += w
                if (currentColumn > column) return false
            }
        }
        return false
    }

    fun setAscii(column: Int, ch: Int, style: Long) {
        if (hasNonOneWidthOrSurrogateChars) {
            setChar(column, ch, style)
            return
        }
        text[column] = ch.toChar()
        styles[column] = style
        version++
    }

    fun setChar(columnToSet: Int, codePoint: Int, style: Long) {
        require(columnToSet in 0 until columns) { "column=$columnToSet" }
        var col = columnToSet
        styles[col] = style
        version++
        val newWidth = WcWidth.width(codePoint)
        if (!hasNonOneWidthOrSurrogateChars) {
            if (codePoint >= Character.MIN_SUPPLEMENTARY_CODE_POINT || newWidth != 1) {
                hasNonOneWidthOrSurrogateChars = true
            } else {
                text[col] = codePoint.toChar()
                return
            }
        }
        val newIsCombining = newWidth <= 0
        val wasExtraColForWideChar = col > 0 && wideCharStartingAt(col - 1)
        if (newIsCombining) {
            if (wasExtraColForWideChar) col--
        } else {
            if (wasExtraColForWideChar) setChar(col - 1, ' '.code, style)
            if (newWidth == 2 && wideCharStartingAt(col + 1)) setChar(col + 1, ' '.code, style)
        }
        var t = text
        val oldStart = findStartOfColumn(col)
        val oldWidth = WcWidth.width(t, oldStart)
        val oldUsed = if (col + oldWidth < columns) findStartOfColumn(col + oldWidth) - oldStart else spaceUsed - oldStart
        if (newIsCombining && WcWidth.zeroWidthCharsCount(t, oldStart, oldStart + oldUsed) >= MAX_COMBINING) return
        cacheCol = col
        cacheIdx = oldStart
        var newUsed = Character.charCount(codePoint)
        if (newIsCombining) newUsed += oldUsed
        val oldNext = oldStart + oldUsed
        val newNext = oldStart + newUsed
        val diff = newUsed - oldUsed
        if (diff > 0) {
            val after = spaceUsed - oldNext
            if (spaceUsed + diff > t.size) {
                val grown = CharArray(t.size + columns)
                System.arraycopy(t, 0, grown, 0, oldNext)
                System.arraycopy(t, oldNext, grown, newNext, after)
                t = grown
                text = grown
            } else {
                System.arraycopy(t, oldNext, t, newNext, after)
            }
        } else if (diff < 0) {
            System.arraycopy(t, oldNext, t, newNext, spaceUsed - oldNext)
        }
        spaceUsed += diff
        Character.toChars(codePoint, t, oldStart + if (newIsCombining) oldUsed else 0)
        if (oldWidth == 2 && newWidth == 1) {
            if (spaceUsed + 1 > t.size) {
                val grown = CharArray(t.size + columns)
                System.arraycopy(t, 0, grown, 0, newNext)
                System.arraycopy(t, newNext, grown, newNext + 1, spaceUsed - newNext)
                t = grown
                text = grown
            } else {
                System.arraycopy(t, newNext, t, newNext + 1, spaceUsed - newNext)
            }
            t[newNext] = ' '
            spaceUsed++
        } else if (oldWidth == 1 && newWidth == 2) {
            require(col != columns - 1) { "wide char in last column" }
            if (col == columns - 2) {
                spaceUsed = newNext
            } else {
                val nextNext = newNext + if (Character.isHighSurrogate(t[newNext])) 2 else 1
                System.arraycopy(t, nextNext, t, newNext, spaceUsed - nextNext)
                spaceUsed -= nextNext - newNext
            }
        }
    }

    private companion object {
        const val SPARE_CAPACITY_FACTOR = 1.5f
        const val MAX_COMBINING = 15
    }
}

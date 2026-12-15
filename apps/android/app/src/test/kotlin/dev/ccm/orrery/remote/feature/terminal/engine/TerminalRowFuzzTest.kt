package dev.ccm.orrery.remote.feature.terminal.engine

import org.junit.Assert.assertEquals
import org.junit.Test
import kotlin.random.Random

class TerminalRowFuzzTest {
    private val alphabet = intArrayOf('a'.code, 'Z'.code, ' '.code, 0x65E5, 0x672C, 0x0301, 0x0302, 0x1EBF, 0x1F680, 0x2B1B, 0x00E9)

    private fun referenceStart(row: TerminalRow, columns: Int, column: Int): Int {
        if (column == columns) return row.spaceUsed
        var col = 0
        var idx = 0
        while (true) {
            var next = idx
            val c = row.text[next++]
            val cp = if (Character.isHighSurrogate(c)) Character.toCodePoint(c, row.text[next++]) else c.code
            val w = WcWidth.width(cp)
            if (w > 0) {
                col += w
                if (col == column) {
                    while (next < row.spaceUsed) {
                        val n = row.text[next]
                        val ncp = if (Character.isHighSurrogate(n)) Character.toCodePoint(n, row.text[next + 1]) else n.code
                        if (WcWidth.width(ncp) <= 0) next += Character.charCount(ncp) else break
                    }
                    return next
                } else if (col > column) {
                    return idx
                }
            }
            idx = next
        }
    }

    private fun widthOf(row: TerminalRow): Int {
        var w = 0
        var i = 0
        while (i < row.spaceUsed) {
            val cp = Character.codePointAt(row.text, i)
            w += maxOf(0, WcWidth.width(cp))
            i += Character.charCount(cp)
        }
        return w
    }

    @Test
    fun randomWritesKeepColumnIndexConsistent() {
        val columns = 24
        val rnd = Random(42)
        repeat(300) {
            val row = TerminalRow(columns, TextStyle.NORMAL)
            repeat(80) {
                val cp = alphabet[rnd.nextInt(alphabet.size)]
                val w = WcWidth.width(cp)
                val col = rnd.nextInt(if (w == 2) columns - 1 else columns)
                row.setChar(col, cp, TextStyle.NORMAL)
                assertEquals(columns, widthOf(row))
                for (c in 0..columns) assertEquals("col=$c", referenceStart(row, columns, c), row.findStartOfColumn(c))
            }
        }
    }

    @Test
    fun sequentialMixedTextMatchesExpected() {
        val e = TerminalEmulator(30, 3, 100)
        val s = "Việt 日本 éx 🚀ok"
        val b = s.toByteArray()
        e.append(b)
        assertEquals(s, e.screen.rowText(0))
    }
}

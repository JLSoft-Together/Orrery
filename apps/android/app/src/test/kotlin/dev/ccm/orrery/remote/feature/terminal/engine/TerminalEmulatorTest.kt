package dev.ccm.orrery.remote.feature.terminal.engine

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class TerminalEmulatorTest {
    private fun emu(cols: Int = 20, rows: Int = 5, scrollback: Int = 100) = TerminalEmulator(cols, rows, scrollback)

    private fun TerminalEmulator.feed(s: String): TerminalEmulator {
        val b = s.toByteArray(Charsets.UTF_8)
        append(b, 0, b.size)
        return this
    }

    private fun TerminalEmulator.line(r: Int) = screen.rowText(r)

    @Test
    fun plainTextAndCrLf() {
        val e = emu().feed("hello\r\nworld")
        assertEquals("hello", e.line(0))
        assertEquals("world", e.line(1))
        assertEquals(1, e.cursorRow)
        assertEquals(5, e.cursorCol)
    }

    @Test
    fun sgrBasicAnd256AndTruecolor() {
        val e = emu().feed("\u001b[1;31mA\u001b[0mB\u001b[38;5;200mC\u001b[48;2;10;20;30mD\u001b[0;2;3;4;7mE\u001b[22;23;24;27mF")
        val a = e.screen.styleAt(0, 0)
        assertEquals(1, TextStyle.foreColor(a))
        assertEquals(TextStyle.BOLD, TextStyle.effect(a) and TextStyle.BOLD)
        assertEquals(TextStyle.NORMAL, e.screen.styleAt(0, 1))
        assertEquals(200, TextStyle.foreColor(e.screen.styleAt(0, 2)))
        assertEquals(0xff0a141e.toInt(), TextStyle.backColor(e.screen.styleAt(0, 3)))
        assertEquals(200, TextStyle.foreColor(e.screen.styleAt(0, 3)))
        val eff = TextStyle.effect(e.screen.styleAt(0, 4))
        assertEquals(TextStyle.DIM or TextStyle.ITALIC or TextStyle.UNDERLINE or TextStyle.INVERSE, eff)
        assertEquals(0, TextStyle.effect(e.screen.styleAt(0, 5)))
        assertEquals("ABCDEF", e.line(0))
    }

    @Test
    fun brightColorsAndDefaults() {
        val e = emu().feed("\u001b[91;104mX\u001b[39;49mY")
        assertEquals(9, TextStyle.foreColor(e.screen.styleAt(0, 0)))
        assertEquals(12, TextStyle.backColor(e.screen.styleAt(0, 0)))
        assertEquals(TextStyle.NORMAL, e.screen.styleAt(0, 1))
    }

    @Test
    fun wideCharsTakeTwoColumns() {
        val e = emu().feed("日本a")
        assertEquals("日本a", e.line(0))
        assertEquals(5, e.cursorCol)
        assertTrue(e.screen.row(0).wideCharStartingAt(0))
        assertTrue(e.screen.row(0).wideCharStartingAt(2))
    }

    @Test
    fun wideCharAtLastColumnWraps() {
        val e = emu(cols = 5).feed("abcd日")
        assertEquals("abcd", e.line(0))
        assertEquals("日", e.line(1))
        assertTrue(e.screen.getLineWrap(0))
    }

    @Test
    fun vietnamesePrecomposedAndCombining() {
        val e = emu(cols = 30).feed("Tiếng Việt\r\né ốx")
        assertEquals("Tiếng Việt", e.line(0))
        assertEquals("é ốx", e.line(1))
        assertEquals(4, e.cursorCol)
    }

    @Test
    fun utf8SplitAcrossAppends() {
        val e = emu()
        val bytes = "ế".toByteArray(Charsets.UTF_8)
        e.append(bytes, 0, 1)
        e.append(bytes, 1, bytes.size - 1)
        assertEquals("ế", e.line(0))
    }

    @Test
    fun invalidUtf8BecomesReplacement() {
        val e = emu()
        e.append(byteArrayOf(0xC3.toByte(), 'a'.code.toByte()))
        assertEquals("�a", e.line(0))
    }

    @Test
    fun autowrapAndDisable() {
        val e = emu(cols = 5).feed("abcdefg")
        assertEquals("abcde", e.line(0))
        assertEquals("fg", e.line(1))
        assertTrue(e.screen.getLineWrap(0))
        val f = emu(cols = 5).feed("\u001b[?7labcdefg")
        assertEquals("abcdg", f.line(0))
        assertEquals("", f.line(1))
        assertFalse(f.isAutoWrap)
    }

    @Test
    fun scrollRegionKeepsOutsideRows() {
        val e = emu(cols = 10, rows = 5).feed("top\r\nr1\r\nr2\r\nr3\r\nbot")
        e.feed("\u001b[2;4r\u001b[4;1H\nnew")
        assertEquals("top", e.line(0))
        assertEquals("r2", e.line(1))
        assertEquals("r3", e.line(2))
        assertEquals("new", e.line(3))
        assertEquals("bot", e.line(4))
        assertEquals(0, e.screen.activeTranscriptRows)
    }

    @Test
    fun altScreenSwitchRestoresMain() {
        val e = emu().feed("main")
        e.feed("\u001b[?1049h")
        assertTrue(e.isAlternateBufferActive)
        assertEquals("", e.line(0))
        e.feed("\u001b[Halt")
        assertEquals("alt", e.line(0))
        e.feed("\u001b[?1049l")
        assertFalse(e.isAlternateBufferActive)
        assertEquals("main", e.line(0))
        assertEquals(4, e.cursorCol)
    }

    @Test
    fun scrollbackRingKeepsNewestLines() {
        val e = emu(cols = 10, rows = 3, scrollback = 100)
        val sb = StringBuilder()
        for (i in 0 until 250) sb.append("L").append(i).append("\r\n")
        e.feed(sb.toString())
        assertEquals(97, e.screen.activeTranscriptRows)
        assertEquals("L248", e.line(0))
        assertEquals("L249", e.line(1))
        assertEquals("", e.line(2))
        assertEquals("L247", e.line(-1))
        assertEquals("L151", e.line(-97))
    }

    @Test
    fun eraseInLineAndDisplay() {
        val e = emu().feed("abcdef\u001b[3G\u001b[K")
        assertEquals("ab", e.line(0))
        e.feed("\r\nxyz\u001b[2J")
        assertEquals("", e.line(0))
        assertEquals("", e.line(1))
        val f = emu().feed("abcdef\u001b[3G\u001b[1K")
        assertEquals("   def", f.line(0))
    }

    @Test
    fun insertAndDeleteChars() {
        val e = emu().feed("abcdef\u001b[1G\u001b[2P")
        assertEquals("cdef", e.line(0))
        e.feed("\u001b[1G\u001b[2@")
        assertEquals("  cdef", e.line(0))
        e.feed("\u001b[1G\u001b[3X")
        assertEquals("   def", e.line(0))
    }

    @Test
    fun insertAndDeleteLines() {
        val e = emu(cols = 5, rows = 4).feed("a\r\nb\r\nc\r\nd")
        e.feed("\u001b[2;1H\u001b[L")
        assertEquals(listOf("a", "", "b", "c"), (0..3).map { e.line(it) })
        e.feed("\u001b[M\u001b[M")
        assertEquals(listOf("a", "c", "", ""), (0..3).map { e.line(it) })
    }

    @Test
    fun tabsAndCursorMoves() {
        val e = emu().feed("a\tb")
        assertEquals(9, e.cursorCol)
        e.feed("\u001b[3;5Hx\u001b[Ay\u001b[2Dz\u001b[Bw")
        assertEquals("a       b", e.line(0))
        assertEquals("    zy", e.line(1))
        assertEquals("    xw", e.line(2))
    }

    @Test
    fun oscTitleIsSwallowed() {
        val e = emu().feed("\u001b]0;my title\u0007ok\u001b]2;t2\u001b\\!")
        assertEquals("ok!", e.line(0))
        assertEquals("t2", e.title)
        val f = emu().feed("\u001b]8;;http://x\u001b\\link\u001b]8;;\u001b\\")
        assertEquals("link", f.line(0))
    }

    @Test
    fun decsetFlags() {
        val e = emu().feed("\u001b[?25l\u001b[?2004h\u001b[?1h")
        assertFalse(e.isCursorEnabled)
        assertTrue(e.isBracketedPaste)
        assertTrue(e.isApplicationCursorKeys)
        e.feed("\u001b[?25h\u001b[?2004l")
        assertTrue(e.isCursorEnabled)
        assertFalse(e.isBracketedPaste)
    }

    @Test
    fun unknownSequencesDoNotPrint() {
        val e = emu().feed("\u001b[>4;2m\u001b[?1004h\u001b[=1u\u001b[?u\u001b[c\u001b[6n\u001b[?2026\$pX")
        assertEquals("X", e.line(0))
    }

    @Test
    fun saveRestoreCursor() {
        val e = emu().feed("ab\u001b7\u001b[3;3Hzz\u001b8c")
        assertEquals("abc", e.line(0))
    }

    @Test
    fun lineDrawingCharset() {
        val e = emu().feed("\u001b(0lqk\u001b(Bq")
        assertEquals("┌─┐q", e.line(0))
    }

    @Test
    fun damageTracksDirtyRowsAndScroll() {
        val e = emu(cols = 10, rows = 4)
        e.damage.consume()
        assertTrue(e.damage.isEmpty)
        e.feed("\u001b[3;1Hx")
        val rows = e.damage.dirtyRows()
        assertEquals(listOf(2), rows.toList())
        e.damage.consume()
        e.feed("\r\n\r\n")
        val d = e.damage.consume()
        assertEquals(1, d.scrolledLines)
        assertFalse(d.full)
    }

    @Test
    fun rowVersionChangesOnWrite() {
        val e = emu()
        val row = e.screen.row(0)
        val v = row.version
        e.feed("x")
        assertNotEquals(v, row.version)
    }

    @Test
    fun reverseIndexScrollsDownAtTop() {
        val e = emu(cols = 5, rows = 3).feed("a\r\nb\r\nc\u001b[H\u001bM")
        assertEquals(listOf("", "a", "b"), (0..2).map { e.line(it) })
    }

    @Test
    fun resizeReflowsWrappedLines() {
        val e = emu(cols = 10, rows = 3).feed("abcdefghij12")
        e.resize(5, 3)
        assertEquals("abcde", e.line(-1))
        assertEquals("fghij", e.line(0))
        assertEquals("12", e.line(1))
    }
}

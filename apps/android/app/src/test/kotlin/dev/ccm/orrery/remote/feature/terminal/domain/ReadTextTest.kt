package dev.ccm.orrery.remote.feature.terminal.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ReadTextTest {
    @Test
    fun stripAnsiRemovesColorsMovesOscAndCharset() {
        val raw = "\u001b[1;31mred\u001b[0m \u001b[2K\u001b[10;5H ok\u001b]0;title\u0007 \u001b(B!\u001b]8;;http://x\u001b\\"
        assertEquals("red  ok !", stripAnsi(raw))
    }

    @Test
    fun stripAnsiKeepsPlainTextAndUnicode() = assertEquals("xin chào ─│╮", stripAnsi("xin chào ─│╮"))

    @Test
    fun cutEscapeAtTheEndLeavesNoJunk() {
        assertEquals("abc", stripAnsi("abc\u001b[3"))
        assertEquals("abc", stripAnsi("abc\u001b"))
    }

    @Test
    fun carriageReturnKeepsTheLastWrite() =
        assertEquals(listOf("a", "progress 90%", "b"), cleanLines("a\r\nprogress 10%\rprogress 90%\r\nb"))

    @Test
    fun collapsesBlankRunsAndTrimsEdges() = assertEquals(listOf("x", "", "y"), cleanLines("\n\nx\n\n\n\ny   \n\n"))

    @Test
    fun dropsControlCharsButKeepsTabs() = assertEquals(listOf("ab\tc"), cleanLines("a\u0007b\tc\u0000"))

    @Test
    fun emptyInputGivesNoLines() {
        assertTrue(cleanLines("").isEmpty())
        assertTrue(cleanLines("\u001b[2J\u001b[H").isEmpty())
    }

    @Test
    fun reflowJoinsAFullLineWithTheNextPart() {
        val lines = listOf("a".repeat(36) + " word", "continues here", "new para")
        assertEquals(listOf("a".repeat(36) + " word continues here", "new para"), reflowLines(lines, 42))
    }

    @Test
    fun reflowLeavesListsIndentsBlanksAndShortLines() {
        val full = "x".repeat(40)
        assertEquals(listOf(full, "- item"), reflowLines(listOf(full, "- item"), 40))
        assertEquals(listOf(full, "  indented"), reflowLines(listOf(full, "  indented"), 40))
        assertEquals(listOf(full, "", "next"), reflowLines(listOf(full, "", "next"), 40))
        assertEquals(listOf("short", "next"), reflowLines(listOf("short", "next"), 40))
    }

    @Test
    fun exactWidthLineJoinsWithoutSpace() = assertEquals(listOf("a".repeat(20) + "bcd"), reflowLines(listOf("a".repeat(20), "bcd"), 20))

    @Test
    fun tinyWidthLeavesLinesAlone() = assertEquals(listOf("a", "b"), reflowLines(listOf("a", "b"), 0))

    @Test
    fun errorWordsMatchInAnyCase() {
        for (s in listOf("Error: x", "build FAILED", "thread panicked", "NullPointerException", "3 errors found")) assertTrue(s, isErrorLine(s))
        assertFalse(isErrorLine("all good"))
    }

    @Test
    fun buildListsErrorIndexes() {
        val doc = ReadDoc.build("ok\nerror: a\nfine\nFAILED b\n")
        assertEquals(listOf("ok", "error: a", "fine", "FAILED b"), doc.lines)
        assertEquals(listOf(1, 3), doc.errors)
    }

    @Test
    fun keepsOnlyTheLast2000Lines() {
        val doc = ReadDoc.build((0 until 2500).joinToString("\n") { "line $it" })
        assertEquals(READ_MAX_LINES, doc.lines.size)
        assertEquals("line 500", doc.lines.first())
        assertEquals("line 2499", doc.lines.last())
    }

    @Test
    fun errorIndexesFollowTheTrimmedList() {
        val raw = (listOf("error early") + (0 until 2000).map { "l$it" } + listOf("error late")).joinToString("\n")
        val doc = ReadDoc.build(raw)
        assertEquals(READ_MAX_LINES, doc.lines.size)
        assertEquals(listOf(READ_MAX_LINES - 1), doc.errors)
    }

    @Test
    fun cutMultibyteBytesDoNotThrow() {
        val bytes = "chào bạn\nok".toByteArray(Charsets.UTF_8)
        assertEquals("ok", ReadDoc.fromBytes(bytes.copyOfRange(2, bytes.size)).lines.last())
    }

    @Test
    fun textJoinsLines() = assertEquals("a\nb", ReadDoc.build("a\nb").text)

    @Test
    fun findLinesIsCaseInsensitive() {
        val lines = listOf("Hello", "world", "HELLO again")
        assertEquals(listOf(0, 2), findLines(lines, "hello"))
        assertTrue(findLines(lines, "  ").isEmpty())
        assertTrue(findLines(lines, "zzz").isEmpty())
    }

    @Test
    fun cyclePosWrapsBothWays() {
        assertEquals(0, cyclePos(3, -1))
        assertEquals(2, cyclePos(3, -1, forward = false))
        assertEquals(0, cyclePos(3, 2))
        assertEquals(2, cyclePos(3, 0, forward = false))
        assertEquals(-1, cyclePos(0, 0))
    }

    @Test
    fun zoomClampKeepsMinAndMax() {
        assertEquals(5f, TerminalZoom.clamp(3f, 5f))
        assertEquals(TerminalZoom.USER_MAX_FONT, TerminalZoom.clamp(99f, 5f))
        assertEquals(12f, TerminalZoom.clamp(12f, 5f))
        assertEquals(5f, TerminalZoom.clamp(Float.NaN, 5f))
        assertEquals(40f, TerminalZoom.clamp(12f, 40f))
    }

    @Test
    fun pinchScalesBySpanAndClamps() {
        assertEquals(15f, TerminalZoom.pinch(10f, 100f, 150f, 4f))
        assertEquals(4f, TerminalZoom.pinch(10f, 100f, 10f, 4f))
        assertEquals(TerminalZoom.USER_MAX_FONT, TerminalZoom.pinch(10f, 100f, 9000f, 4f))
        assertEquals(10f, TerminalZoom.pinch(10f, 0f, 50f, 4f))
    }

    @Test
    fun parseRejectsJunk() {
        assertEquals(12.5f, TerminalZoom.parse("12.50"))
        assertNull(TerminalZoom.parse(null))
        assertNull(TerminalZoom.parse("abc"))
        assertNull(TerminalZoom.parse("-3"))
        assertNull(TerminalZoom.parse("NaN"))
    }

    @Test
    fun keyCarriesVersionAndPane() = assertEquals("term.font.v1.p1", TerminalZoom.key("p1"))
}

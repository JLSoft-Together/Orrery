package dev.ccm.orrery.remote.feature.terminal.engine

import dev.ccm.orrery.remote.feature.terminal.domain.PtySnapshot
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SnapshotAndAnchorTest {
    private fun TerminalEmulator.text(): List<String> =
        (-mainBuffer.activeTranscriptRows until rows).map { mainBuffer.rowText(it).trimEnd() }.filter { it.isNotEmpty() }

    private fun TerminalEmulator.screenText(): List<String> =
        (-screen.activeTranscriptRows until rows).map { screen.rowText(it).trimEnd() }.filter { it.isNotEmpty() }

    private fun snapshot(from: Int, to: Int, cursorRow: Int): ByteArray {
        val lines = (from..to).joinToString("\u001b[m\r\n") { "\u001b[mline-$it" }
        return "$lines\u001b[m\u001b[$cursorRow;8H".toByteArray()
    }

    private fun fill(t: TerminalEmulator, n: Int) = t.appendText((1..n).joinToString("\r\n") { "L$it" })

    private fun conptyRepaint(t: TerminalEmulator, first: Int, last: Int) {
        val b = StringBuilder("\u001b[H")
        for (i in first..last) {
            b.append("L$i\u001b[K")
            if (i < last) b.append("\r\n")
        }
        b.append("\u001b[J\u001b[${last - first + 1};${"L$last".length + 1}H")
        t.appendText(b.toString())
    }

    @Test
    fun parseNeedsColsRowsAndStringData() {
        fun ev(vararg p: Pair<String, Any>) = buildJsonObject {
            for ((k, v) in p) put(k, if (v is Number) JsonPrimitive(v) else JsonPrimitive(v.toString()))
        }
        assertEquals(19, PtySnapshot.parse(ev("cols" to 80, "rows" to 19, "data" to "x"))?.rows)
        assertNull(PtySnapshot.parse(ev("cols" to 80, "rows" to 19)))
        assertNull(PtySnapshot.parse(ev("cols" to 0, "rows" to 19, "data" to "")))
        assertNull(PtySnapshot.parse(ev("cols" to "80", "rows" to 19, "data" to "")))
    }

    @Test
    fun aSnapshotResetsResizesAndReplacesWhatWasThere() {
        val t = TerminalEmulator(80, 41, 5000)
        t.appendText((0 until 300).joinToString("\r\n") { "stale-$it" })
        t.appendText("\u001b[?2004h\u001b[?1h\u001b[?25l")
        t.applySnapshot(80, 19, snapshot(1, 41, 19))
        assertEquals(listOf(80, 19), listOf(t.columns, t.rows))
        assertFalse(t.isBracketedPaste)
        assertFalse(t.isApplicationCursorKeys)
        assertTrue(t.isCursorEnabled)
        assertEquals(listOf(18, 7), listOf(t.cursorRow, t.cursorCol))
        t.appendText("\r\nline-42\r\n")
        assertEquals((1..42).map { "line-$it" }, t.text())
    }

    @Test
    fun aSnapshotLeavesTheAlternateScreenOfTheOldState() {
        val t = TerminalEmulator(40, 10, 5000)
        t.appendText("main\r\n\u001b[?1049hfull screen app")
        assertTrue(t.isAlternateBufferActive)
        t.applySnapshot(40, 10, snapshot(1, 3, 4))
        assertFalse(t.isAlternateBufferActive)
        assertEquals(listOf("line-1", "line-2", "line-3"), t.screenText())
    }

    @Test
    fun growingKeepsLinesInPlaceSoARepaintLosesNothing() {
        val t = TerminalEmulator(30, 19, 5000)
        fill(t, 100)
        t.resize(30, 41)
        conptyRepaint(t, 82, 100)
        assertEquals((1..100).map { "L$it" }, t.text())
        assertEquals(18, t.cursorRow)
    }

    @Test
    fun thePlainTerminalDropsTheLinesItPulledFromScrollback() {
        val t = TerminalEmulator(30, 19, 5000, anchorOnGrow = false)
        fill(t, 100)
        t.resize(30, 41)
        conptyRepaint(t, 82, 100)
        assertTrue(t.text().size < 100)
    }

    @Test
    fun shrinkingAndWidthChangesBehaveLikeThePlainTerminal() {
        val a = TerminalEmulator(30, 41, 5000)
        val p = TerminalEmulator(30, 41, 5000, anchorOnGrow = false)
        fill(a, 100)
        fill(p, 100)
        a.resize(30, 19)
        p.resize(30, 19)
        assertEquals(p.text(), a.text())
        assertEquals(p.cursorRow, a.cursorRow)
        a.resize(40, 30)
        p.resize(40, 30)
        assertEquals(p.text(), a.text())
    }

    @Test
    fun growingWithAShortBufferAddsNoExtraLines() {
        val t = TerminalEmulator(30, 19, 5000)
        fill(t, 5)
        t.resize(30, 41)
        assertEquals(41, t.mainBuffer.activeRows)
        assertEquals(4, t.cursorRow)
    }

    @Test
    fun fitToResizesOnlyWhenTheSizeDiffers() {
        val t = TerminalEmulator(30, 19, 100)
        t.damage.consume()
        t.fitTo(30, 19)
        assertFalse(t.damage.full)
        t.fitTo(30, 20)
        assertTrue(t.damage.full)
        assertEquals(20, t.rows)
    }
}

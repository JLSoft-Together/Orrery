package dev.ccm.orrery.remote.feature.terminal.engine

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

class TerminalModelTest {
    private fun TerminalModel.feed(s: String) = append(s.toByteArray())

    @Test
    fun unchangedRowsAreSharedBetweenFrames() {
        val m = TerminalModel(20, 4, 100)
        m.feed("one\r\ntwo")
        val a = m.frame()
        m.feed("!")
        val b = m.frame()
        assertSame(a.screen[0], b.screen[0])
        assertNotSame(a.screen[1], b.screen[1])
        assertEquals("two!", b.screen[1].plainText())
        assertEquals("two", a.screen[1].plainText())
    }

    @Test
    fun scrolledRowsKeepTheirFrozenCopyInHistory() {
        val m = TerminalModel(20, 3, 100)
        m.feed("a\r\nb\r\nc")
        val first = m.frame()
        m.feed("\r\nd\r\ne")
        val next = m.frame()
        assertEquals(2, next.transcriptRows)
        val history = m.history(-2, 0)
        assertEquals(listOf("a", "b"), history.map { it.plainText() })
        assertSame(first.screen[0], history[0])
        assertEquals(listOf("c", "d", "e"), next.screenText())
    }

    @Test
    fun frameCarriesCursorModesAndDamage() {
        val m = TerminalModel(10, 3, 100)
        m.frame()
        m.feed("\u001b[?2004h\u001b[?1hab")
        val f = m.frame()
        assertTrue(f.bracketedPaste)
        assertTrue(f.applicationCursorKeys)
        assertEquals(2, f.cursorCol)
        assertEquals(1, f.damage.dirtyRows)
        assertEquals(0, m.frame().damage.dirtyRows)
    }

    @Test
    fun snapshotThroughTheModelReplacesHistory() {
        val m = TerminalModel(20, 3, 100)
        m.feed((1..20).joinToString("\r\n") { "old-$it" })
        m.applySnapshot(20, 4, "x\r\ny".toByteArray())
        val f = m.frame()
        assertEquals(4, f.rows)
        assertEquals(0, f.transcriptRows)
        assertEquals(listOf("x", "y", "", ""), f.screenText())
    }

    @Test
    fun longLineWrappingAtTheBottomFillsEveryRow() {
        val m = TerminalModel(10, 3, 100)
        m.feed("klmnopqrst".repeat(2) + "\r\n\r\n" + "abcdefghij".repeat(5))
        val f = m.frame()
        assertEquals(List(3) { "abcdefghij" }, f.screenText())
        assertEquals(listOf("abcdefghij", "abcdefghij"), m.history(-2, 0).map { it.plainText() })
    }

    @Test
    fun readersOnAnotherThreadNeverSeeATornRow() {
        val m = TerminalModel(80, 24, 2000, sliceBytes = 512)
        val line = ("0123456789".repeat(8)).toByteArray()
        val data = ByteArray(line.size * 3000).also { out ->
            for (i in 0 until 3000) System.arraycopy(line, 0, out, i * line.size, line.size)
        }
        val pool = Executors.newSingleThreadExecutor()
        val done = CountDownLatch(1)
        pool.execute {
            m.append(data)
            done.countDown()
        }
        var reads = 0
        while (done.count > 0) {
            val f = m.frame()
            for (row in f.screen) {
                val text = row.plainText()
                assertTrue(text, text.isEmpty() || line.toString(Charsets.US_ASCII).startsWith(text))
            }
            m.history(-10, 0)
            reads++
        }
        assertTrue(done.await(5, TimeUnit.SECONDS))
        pool.shutdown()
        assertTrue(reads > 0)
    }
}

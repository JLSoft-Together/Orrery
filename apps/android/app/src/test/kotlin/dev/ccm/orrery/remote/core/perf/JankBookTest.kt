package dev.ccm.orrery.remote.core.perf

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class JankBookTest {
    private val ms = 1_000_000L

    @Test
    fun groupsFramesPerScreenAndCountsJank() {
        val book = JankBook()
        repeat(98) { book.record("chat", 10 * ms, false) }
        book.record("chat", 40 * ms, true)
        book.record("chat", 60 * ms, true)
        repeat(5) { book.record("terminal", 8 * ms, false) }
        val rows = book.drain().associateBy { it.screen }
        val chat = rows.getValue("chat")
        assertEquals(100, chat.frames)
        assertEquals(2, chat.janky)
        assertEquals(10, chat.p50Ms)
        assertEquals(10, chat.p90Ms)
        assertEquals(40, chat.p99Ms)
        assertEquals(60, chat.maxMs)
        assertEquals(2.0, chat.jankPercent, 0.001)
        assertEquals(5, rows.getValue("terminal").frames)
    }

    @Test
    fun drainClearsAndLineIsReadable() {
        val book = JankBook()
        book.record("diff", 16 * ms, false)
        val line = book.drain().single().line()
        assertTrue(line.startsWith("screen=diff frames=1 janky=0"))
        assertTrue(book.drain().isEmpty())
    }
}

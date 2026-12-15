package dev.ccm.orrery.remote.feature.terminal.domain

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Test

class TerminalDomainTest {
    @Test
    fun lfBecomesCrLfOnce() {
        val out = ReplayChunks.lfToCrLf("a\nb\r\nc\n".toByteArray())
        assertArrayEquals("a\r\nb\r\nc\r\n".toByteArray(), out)
        assertEquals(3, ReplayChunks.countLines(out))
        assertEquals(3, ReplayChunks.chunkCount(9, 4))
        assertEquals(0, ReplayChunks.chunkCount(0, 4))
    }

    @Test
    fun percentiles() {
        val s = FrameStats(capacity = 4)
        listOf(5L, 1L, 3L, 2L, 4L).forEach(s::add)
        assertEquals(5L, s.max)
        assertEquals(3L, s.percentile(50.0))
        assertEquals(4L, s.percentile(100.0))
        assertEquals(3.0, s.mean(), 0.0001)
        assertEquals(2L, FrameStats.percentileOf(longArrayOf(1, 2, 3), 50.0))
        s.clear()
        assertEquals(0L, s.percentile(50.0))
    }
}

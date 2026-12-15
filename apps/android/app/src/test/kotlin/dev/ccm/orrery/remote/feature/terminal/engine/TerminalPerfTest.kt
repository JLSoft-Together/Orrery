package dev.ccm.orrery.remote.feature.terminal.engine

import dev.ccm.orrery.remote.feature.terminal.domain.FrameStats
import dev.ccm.orrery.remote.feature.terminal.domain.ReplayChunks
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class TerminalPerfTest {
    private fun fixture(): ByteArray {
        val repo = System.getProperty("orrery.repo") ?: error("orrery.repo not set")
        return ReplayChunks.lfToCrLf(File(repo, "apps/mobile/assets/fixture.ansi").readBytes())
    }

    @Test
    fun parseThroughput() {
        val data = fixture()
        repeat(5) { TerminalEmulator(120, 40, 2000).append(data) }
        val runs = 20
        val times = LongArray(runs)
        for (i in 0 until runs) {
            val e = TerminalEmulator(120, 40, 2000)
            val t0 = System.nanoTime()
            e.append(data)
            times[i] = System.nanoTime() - t0
        }
        val p50 = FrameStats.percentileOf(times, 50.0)
        val mbPerSec = data.size / 1_048_576.0 / (p50 / 1e9)
        val chunked = TerminalEmulator(120, 40, 2000)
        val t1 = System.nanoTime()
        var off = 0
        while (off < data.size) {
            val len = minOf(4096, data.size - off)
            chunked.append(data, off, len)
            off += len
        }
        val chunkedMs = (System.nanoTime() - t1) / 1e6
        println("PERF jvm parse fixture=${data.size}B p50=${"%.2f".format(p50 / 1e6)}ms throughput=${"%.1f".format(mbPerSec)}MB/s chunked4k=${"%.2f".format(chunkedMs)}ms")
        assertTrue(mbPerSec > 1.0)
    }

    @Test
    fun fillTenThousandLines() {
        val line = "\u001b[33mline\u001b[0m \u001b[38;2;10;200;120mtruecolor Tiếng Việt ⬛ 日本 filler ${"x".repeat(60)}\u001b[0m\r\n".toByteArray()
        repeat(2) { warm ->
            val rt = Runtime.getRuntime()
            System.gc()
            val before = rt.totalMemory() - rt.freeMemory()
            val e = TerminalEmulator(120, 40, 10_000)
            val t0 = System.nanoTime()
            for (i in 0 until 10_100) e.append(line)
            val ms = (System.nanoTime() - t0) / 1e6
            System.gc()
            val after = rt.totalMemory() - rt.freeMemory()
            assertEquals(10_000 - 40, e.screen.activeTranscriptRows)
            if (warm == 1) {
                println("PERF jvm fill10k bytes=${line.size * 10_100} ms=${"%.1f".format(ms)} heapDelta=${"%.1f".format((after - before) / 1_048_576.0)}MB transcript=${e.screen.activeTranscriptRows}")
            }
            assertTrue(e.screen.rowText(-1).startsWith("line"))
        }
    }
}

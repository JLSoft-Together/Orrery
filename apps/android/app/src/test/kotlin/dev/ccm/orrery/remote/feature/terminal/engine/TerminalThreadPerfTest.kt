package dev.ccm.orrery.remote.feature.terminal.engine

import dev.ccm.orrery.remote.feature.terminal.domain.FrameStats
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertTrue
import org.junit.Test

object ColdParseProbe {
    fun snapshotPayload(lines: Int = 2000): ByteArray {
        val b = StringBuilder()
        for (i in 1..lines) {
            b.append("\u001b[3${i % 8}m$i\u001b[0m \u001b[38;2;10;200;120mTiếng Việt có dấu\u001b[0m 日本 ")
            b.append("x".repeat(40)).append("\r\n")
        }
        return b.toString().toByteArray()
    }

    fun parseMillis(data: ByteArray): Double {
        val m = TerminalModel(120, 40, 2000)
        val t0 = System.nanoTime()
        m.append(data)
        m.frame()
        return (System.nanoTime() - t0) / 1e6
    }

    @JvmStatic
    fun main(args: Array<String>) {
        val data = snapshotPayload()
        println("COLD ${parseMillis(data)} ${data.size}")
    }
}

class TerminalThreadPerfTest {
    @Test
    fun coldJvmVersusWarmParseOfASnapshot() {
        val java = File(System.getProperty("java.home"), "bin/java").path
        val argFile = File.createTempFile("cold-parse", ".args").apply { deleteOnExit() }
        argFile.writeText("-cp\n\"" + System.getProperty("java.class.path").replace("\\", "/") + "\"\n")
        val proc = ProcessBuilder(java, "@" + argFile.path, ColdParseProbe::class.java.name)
            .redirectErrorStream(true)
            .start()
        val out = proc.inputStream.bufferedReader().readText()
        assertTrue(proc.waitFor(60, TimeUnit.SECONDS))
        val cold = Regex("COLD ([0-9.]+) ([0-9]+)").find(out)
        val data = ColdParseProbe.snapshotPayload()
        repeat(10) { ColdParseProbe.parseMillis(data) }
        val warm = LongArray(20) { (ColdParseProbe.parseMillis(data) * 1e6).toLong() }
        val warmMs = FrameStats.percentileOf(warm, 50.0) / 1e6
        val mb = data.size / 1_048_576.0
        val coldMs = cold?.groupValues?.get(1)?.toDouble()
        println(
            "PERF snapshot bytes=${data.size} cold=${coldMs?.let { "%.1f".format(it) } ?: "n/a"}ms " +
                "(${coldMs?.let { "%.1f".format(mb / (it / 1e3)) } ?: "n/a"}MB/s) warm p50=${"%.2f".format(warmMs)}ms " +
                "(${"%.1f".format(mb / (warmMs / 1e3))}MB/s)",
        )
        assertTrue(warmMs > 0)
    }

    @Test
    fun uiReadsStayShortWhileAnotherThreadParses() {
        val data = ColdParseProbe.snapshotPayload(6000)
        val m = TerminalModel(120, 40, 2000)
        val pool = Executors.newSingleThreadExecutor()
        val done = CountDownLatch(1)
        val frameNanos = ArrayList<Long>()
        val historyNanos = ArrayList<Long>()
        val parseStart = System.nanoTime()
        var parseNanos = 0L
        pool.execute {
            m.append(data)
            parseNanos = System.nanoTime() - parseStart
            done.countDown()
        }
        while (done.count > 0) {
            val t0 = System.nanoTime()
            m.frame()
            val t1 = System.nanoTime()
            m.history(-40, 0)
            val t2 = System.nanoTime()
            frameNanos += t1 - t0
            historyNanos += t2 - t1
        }
        assertTrue(done.await(10, TimeUnit.SECONDS))
        pool.shutdown()
        val f = frameNanos.toLongArray()
        val h = historyNanos.toLongArray()
        println(
            "PERF uiRead bytes=${data.size} parse=${"%.1f".format(parseNanos / 1e6)}ms reads=${f.size} " +
                "frame p50=${"%.3f".format(FrameStats.percentileOf(f, 50.0) / 1e6)} p95=${"%.3f".format(FrameStats.percentileOf(f, 95.0) / 1e6)} max=${"%.3f".format((f.maxOrNull() ?: 0) / 1e6)}ms " +
                "history40 p50=${"%.3f".format(FrameStats.percentileOf(h, 50.0) / 1e6)} max=${"%.3f".format((h.maxOrNull() ?: 0) / 1e6)}ms",
        )
        assertTrue(f.isNotEmpty())
    }
}

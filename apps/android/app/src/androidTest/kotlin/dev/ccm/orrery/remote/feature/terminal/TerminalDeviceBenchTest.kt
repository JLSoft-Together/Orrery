package dev.ccm.orrery.remote.feature.terminal

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Picture
import android.graphics.RenderNode
import android.os.Build
import android.util.Log
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.filters.SdkSuppress
import androidx.test.platform.app.InstrumentationRegistry
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.terminal.domain.FrameStats
import dev.ccm.orrery.remote.feature.terminal.domain.ReplayChunks
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalColors
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator
import dev.ccm.orrery.remote.feature.terminal.ui.RowPainter
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
@SdkSuppress(minSdkVersion = 29)
class TerminalDeviceBenchTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val widthPx = 1080
    private val cols = 120
    private val rows = 40

    private fun fixture(): ByteArray =
        ReplayChunks.lfToCrLf(context.resources.openRawResource(R.raw.terminal_fixture).use { it.readBytes() })

    private fun painter(): RowPainter {
        val tf = context.resources.getFont(R.font.cascadia_mono_terminal)
        val size = RowPainter.fitTextSize(tf, widthPx.toFloat(), cols)
        return RowPainter(tf, size, TerminalColors(0xffe5e5ea.toInt(), 0xff030304.toInt(), 0xffe5e5ea.toInt()))
    }

    private fun log(msg: String) {
        Log.i(TAG, msg)
        println("$TAG $msg")
    }

    private fun ms(v: Long) = "%.3f".format(v / 1e6)

    private fun summary(name: String, samples: LongArray) {
        log("$name n=${samples.size} p50=${ms(FrameStats.percentileOf(samples, 50.0))}ms p95=${ms(FrameStats.percentileOf(samples, 95.0))}ms max=${ms(samples.max())}ms")
    }

    private fun filledEmulator(): TerminalEmulator {
        val e = TerminalEmulator(cols, rows, 2000)
        e.append(fixture())
        return e
    }

    @Test
    fun parseThroughput() {
        val data = fixture()
        repeat(3) { TerminalEmulator(cols, rows, 2000).append(data) }
        val runs = 15
        val t = LongArray(runs)
        for (i in 0 until runs) {
            val e = TerminalEmulator(cols, rows, 2000)
            val t0 = System.nanoTime()
            var off = 0
            while (off < data.size) {
                val len = minOf(4096, data.size - off)
                e.append(data, off, len)
                off += len
            }
            t[i] = System.nanoTime() - t0
        }
        val p50 = FrameStats.percentileOf(t, 50.0)
        val mbs = data.size / 1_048_576.0 / (p50 / 1e9)
        log("parse fixture=${data.size}B chunk=4KB p50=${ms(p50)}ms throughput=${"%.1f".format(mbs)}MB/s perChunk=${"%.3f".format(p50 / 1e6 / (data.size / 4096.0))}ms")
        assertTrue(mbs > 0.5)
    }

    @Test
    fun redrawFullAndPartial() {
        val e = filledEmulator()
        val p = painter()
        val h = (rows * p.cellHeight).toInt()
        log("cell=${"%.2f".format(p.cellWidth)}x${p.cellHeight}px viewport=${widthPx}x$h")
        val n = 1000
        val picFull = LongArray(n)
        val picPartial = LongArray(n)
        val bmpFull = LongArray(n)
        val nodeFull = LongArray(n)
        val nodePartial = LongArray(n)
        val bitmap = Bitmap.createBitmap(widthPx, h, Bitmap.Config.ARGB_8888)
        val bmpCanvas = Canvas(bitmap)
        val node = if (Build.VERSION.SDK_INT >= 29) RenderNode("row") else null
        node?.setPosition(0, 0, widthPx, h)
        for (k in 0 until n + 200) {
            val i = k - 200
            val pic = Picture()
            var t0 = System.nanoTime()
            val c = pic.beginRecording(widthPx, h)
            for (r in 0 until rows) p.drawRow(c, e.screen.row(r), r * p.cellHeight)
            pic.endRecording()
            if (i >= 0) picFull[i] = System.nanoTime() - t0
            val dirty = 1 + (k % 3)
            val pic2 = Picture()
            t0 = System.nanoTime()
            val c2 = pic2.beginRecording(widthPx, (dirty * p.cellHeight).toInt())
            for (r in 0 until dirty) p.drawRow(c2, e.screen.row(rows - 1 - r), r * p.cellHeight)
            pic2.endRecording()
            if (i >= 0) picPartial[i] = System.nanoTime() - t0
            t0 = System.nanoTime()
            bitmap.eraseColor(0xff030304.toInt())
            for (r in 0 until rows) p.drawRow(bmpCanvas, e.screen.row(r), r * p.cellHeight)
            if (i >= 0) bmpFull[i] = System.nanoTime() - t0
            if (node != null && Build.VERSION.SDK_INT >= 29) {
                t0 = System.nanoTime()
                val rc = node.beginRecording()
                for (r in 0 until rows) p.drawRow(rc, e.screen.row(r), r * p.cellHeight)
                node.endRecording()
                if (i >= 0) nodeFull[i] = System.nanoTime() - t0
                t0 = System.nanoTime()
                val rc2 = node.beginRecording(widthPx, (dirty * p.cellHeight).toInt())
                for (r in 0 until dirty) p.drawRow(rc2, e.screen.row(rows - 1 - r), r * p.cellHeight)
                node.endRecording()
                if (i >= 0) nodePartial[i] = System.nanoTime() - t0
            }
        }
        summary("full120x40 picture-record", picFull)
        summary("full120x40 rendernode-record", nodeFull)
        summary("full120x40 software-bitmap-raster", bmpFull)
        summary("partial1-3rows picture-record", picPartial)
        summary("partial1-3rows rendernode-record", nodePartial)
        bitmap.recycle()
    }

    @Test
    fun keystrokeEcho() {
        val e = filledEmulator()
        val p = painter()
        val node = RenderNode("echo").apply { setPosition(0, 0, widthPx, p.cellHeight.toInt()) }
        val n = 500
        val t = LongArray(n)
        val key = byteArrayOf('x'.code.toByte())
        val back = "\b \b".toByteArray()
        for (k in 0 until n + 50) {
            val t0 = System.nanoTime()
            e.append(if (k % 2 == 0) key else back)
            val dirty = e.damage.dirtyRows()
            e.damage.consume()
            val rc = node.beginRecording()
            for (r in dirty) p.drawRow(rc, e.screen.row(r), 0f)
            node.endRecording()
            if (k >= 50) t[k - 50] = System.nanoTime() - t0
        }
        summary("keystroke parse+damage+record", t)
    }

    @Test
    fun scrollTenThousandLines() {
        val rt = Runtime.getRuntime()
        System.gc()
        val before = rt.totalMemory() - rt.freeMemory()
        val e = TerminalEmulator(cols, rows, 10_000)
        val line = "\u001b[33mline\u001b[0m \u001b[38;2;10;200;120mtruecolor Tiếng Việt ⬛ 日本 filler ${"x".repeat(60)}\u001b[0m\r\n".toByteArray()
        val t0 = System.nanoTime()
        for (i in 0 until 10_100) e.append(line)
        val fillMs = (System.nanoTime() - t0) / 1e6
        System.gc()
        val after = rt.totalMemory() - rt.freeMemory()
        log("fill10k ms=${"%.1f".format(fillMs)} transcript=${e.screen.activeTranscriptRows} heapDelta=${"%.1f".format((after - before) / 1_048_576.0)}MB")
        val p = painter()
        val node = RenderNode("scroll").apply { setPosition(0, 0, widthPx, (rows * p.cellHeight).toInt()) }
        val rowNode = RenderNode("row").apply { setPosition(0, 0, widthPx, p.cellHeight.toInt()) }
        val steps = 3000
        val full = LongArray(steps)
        val incremental = LongArray(steps)
        val top = -e.screen.activeTranscriptRows
        for (s in 0 until steps) {
            val first = top + (s * 3) % (e.screen.activeTranscriptRows)
            var t1 = System.nanoTime()
            val rc = node.beginRecording()
            for (r in 0 until rows) p.drawRow(rc, e.screen.row(first + r), r * p.cellHeight)
            node.endRecording()
            full[s] = System.nanoTime() - t1
            t1 = System.nanoTime()
            for (r in 0 until 3) {
                val rrc = rowNode.beginRecording()
                p.drawRow(rrc, e.screen.row(minOf(first + rows - 1 + r, rows - 1)), 0f)
                rowNode.endRecording()
            }
            incremental[s] = System.nanoTime() - t1
        }
        summary("scroll10k fullViewport(40rows)/step", full)
        summary("scroll10k incremental(3 new rows)/step", incremental)
    }

    private companion object {
        const val TAG = "OrreryTermBench"
    }
}

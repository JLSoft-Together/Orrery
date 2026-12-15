package dev.ccm.orrery.remote.feature.terminal.ui

import android.graphics.Bitmap
import android.graphics.Canvas
import androidx.test.core.app.ApplicationProvider
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalColors
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35])
class KeystrokeLatencyTest {
    private val dispatcher = UnconfinedTestDispatcher()

    @Before
    fun setUp() = Dispatchers.setMain(dispatcher)

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun pct(sorted: List<Long>, p: Double): Double = sorted[((sorted.size - 1) * p).toInt()] / 1e6

    @Test
    fun keystrokeToPaintedRowStaysUnderOneFrame() {
        val sessions = FakeSessions()
        val vm = TerminalPaneViewModel("m1", "a", "s1", kotlinx.coroutines.flow.MutableStateFlow(ctx()), sessions, FakeActions(), FakeFonts(), { null }, CoroutineScope(dispatcher))
        val session = sessions.opened.single()
        session.echo = true
        session.model.fit(120, 40)
        session.write(TerminalHarness.fixture())
        val typeface = TerminalFonts.typeface(ApplicationProvider.getApplicationContext<android.content.Context>().resources)
        val painter = RowPainter(typeface, 27f, TerminalColors(0xffe5e5ea.toInt(), 0xff030304.toInt(), 0xffe5e5ea.toInt()))
        val bitmap = Bitmap.createBitmap((painter.cellWidth * 120).toInt() + 1, painter.cellHeight.toInt() + 1, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bitmap)
        val samples = ArrayList<Long>()
        repeat(400) { i ->
            val start = System.nanoTime()
            if (i % 5 == 0) vm.pressKey(ExtraKey.Left) else vm.sendText(('a' + i % 26).toString())
            val frame = vm.view.frame
            painter.drawRow(canvas, frame.screen[frame.cursorRow], 0f)
            samples += System.nanoTime() - start
        }
        val warm = samples.drop(100).sorted()
        val full = ArrayList<Long>()
        repeat(60) {
            val start = System.nanoTime()
            val frame = vm.view.frame
            for (row in frame.screen) painter.drawRow(canvas, row, 0f)
            full += System.nanoTime() - start
        }
        val fullSorted = full.drop(10).sorted()
        println(
            "KEYSTROKE p50=%.3fms p95=%.3fms max=%.3fms; FULL-REDRAW %d rows p50=%.3fms p95=%.3fms".format(
                pct(warm, 0.5), pct(warm, 0.95), warm.last() / 1e6, vm.view.frame.rows, pct(fullSorted, 0.5), pct(fullSorted, 0.95),
            ),
        )
        assertTrue(pct(warm, 0.95) < 16.0)
        assertTrue(pct(fullSorted, 0.95) < 16.0)
    }
}

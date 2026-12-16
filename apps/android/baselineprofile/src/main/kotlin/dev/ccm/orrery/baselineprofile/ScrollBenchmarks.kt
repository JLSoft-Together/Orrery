package dev.ccm.orrery.baselineprofile

import androidx.benchmark.macro.BaselineProfileMode
import androidx.benchmark.macro.CompilationMode
import androidx.benchmark.macro.FrameTimingMetric
import androidx.benchmark.macro.MacrobenchmarkScope
import androidx.benchmark.macro.junit4.MacrobenchmarkRule
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class ScrollBenchmarks {
    @get:Rule
    val rule = MacrobenchmarkRule()

    private val mode = CompilationMode.Partial(BaselineProfileMode.Require)

    private fun measure(open: MacrobenchmarkScope.() -> Unit, scroll: MacrobenchmarkScope.() -> Unit) =
        rule.measureRepeated(
            packageName = TARGET_PACKAGE,
            metrics = listOf(FrameTimingMetric()),
            iterations = 8,
            startupMode = null,
            compilationMode = mode,
            setupBlock = {
                killProcess()
                pressHome()
                ensureReady()
                open()
            },
        ) {
            scroll()
        }

    @Test
    fun chatScroll() = measure(
        open = {
            openMachineHome()
            openChat()
        },
        scroll = {
            flingUp(3)
            flingDown(3)
        },
    )

    @Test
    fun terminalScroll() = measure(
        open = {
            openMachineHome()
            openChat()
            openTerminalFromChat()
        },
        scroll = {
            flingDown(3)
            flingUp(3)
        },
    )

    @Test
    fun diffScroll() = measure(
        open = {
            openMachineHome()
            openDiffFromMachineHome()
        },
        scroll = {
            flingDown(4)
            flingUp(4)
        },
    )
}

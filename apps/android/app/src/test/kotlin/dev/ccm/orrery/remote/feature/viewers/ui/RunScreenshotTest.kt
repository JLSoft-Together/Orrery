package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunLogScreen
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunScreen
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.resetMain
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
abstract class RunShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private val h = RunHarness()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { content() } }
        h.scheduler.runCurrent()
        rule.mainClock.advanceTimeBy(500)
        h.scheduler.runCurrent()
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/run_${name}_${mode}_$suffix.png")
    }

    protected fun page(dark: Boolean) = shoot("page", dark) { RunScreen(h.run(), onBack = {}, onOpenLog = {}) }

    protected fun log(dark: Boolean) = shoot("log", dark) { RunLogScreen(h.log(), title = "Debug app", onBack = {}, onOpenChat = {}) }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class RunShotsEnTest : RunShots("en") {
    @Test fun pageLight() = page(false)

    @Test fun pageDark() = page(true)

    @Test fun logLight() = log(false)

    @Test fun logDark() = log(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class RunShotsViTest : RunShots("vi") {
    @Test fun pageLight() = page(false)

    @Test fun logLight() = log(false)
}

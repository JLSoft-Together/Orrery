package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
abstract class ViewerShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private val h = ViewerHarness()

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
        rule.onRoot().captureRoboImage("src/test/screenshots/viewers_${name}_${mode}_$suffix.png")
    }

    protected fun explorer(dark: Boolean) {
        Dispatchers.setMain(h.dispatcher)
        val vm = h.explorer()
        h.scheduler.runCurrent()
        vm.toggle(vm.ui.value.rows.first { it.entry.name == "lib" }.entry)
        h.scheduler.runCurrent()
        shoot("explorer", dark) { ExplorerScreen(vm, onBack = {}, onOpenFile = {}) }
    }

    protected fun code(dark: Boolean) {
        Dispatchers.setMain(h.dispatcher)
        val vm = h.file(line = 8)
        h.scheduler.runCurrent()
        shoot("code", dark) { FileScreen(vm, onBack = {}) }
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class ViewerShotsEnTest : ViewerShots("en") {
    @Test fun explorerLight() = explorer(false)

    @Test fun explorerDark() = explorer(true)

    @Test fun codeLight() = code(false)

    @Test fun codeDark() = code(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h800dp-xxhdpi")
class ViewerShotsViTest : ViewerShots("vi") {
    @Test fun explorerLight() = explorer(false)

    @Test fun codeLight() = code(false)
}

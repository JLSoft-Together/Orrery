package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewComment
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesScreen
import dev.ccm.orrery.remote.feature.viewers.ui.diff.DiffScreen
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
abstract class DiffShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private val h = DiffHarness()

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
        rule.onRoot().captureRoboImage("src/test/screenshots/diff_${name}_${mode}_$suffix.png")
    }

    protected fun changes(dark: Boolean) {
        val review = h.review()
        review.toggleReviewed("lib/a.kt")
        shoot("changes", dark) { ChangesScreen(h.changes(), review, onBack = {}, onOpenDiff = { _, _ -> }, onOpenChat = {}) }
    }

    protected fun diff(dark: Boolean) {
        val review = h.review()
        review.put(ReviewComment("lib/a.kt", false, 2, "new line", "rename"))
        shoot("view", dark) { DiffScreen(h.panel(), review, onBack = {}, onOpenChat = {}) }
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class DiffShotsEnTest : DiffShots("en") {
    @Test fun changesLight() = changes(false)

    @Test fun changesDark() = changes(true)

    @Test fun diffLight() = diff(false)

    @Test fun diffDark() = diff(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class DiffShotsViTest : DiffShots("vi") {
    @Test fun changesLight() = changes(false)

    @Test fun diffLight() = diff(false)
}

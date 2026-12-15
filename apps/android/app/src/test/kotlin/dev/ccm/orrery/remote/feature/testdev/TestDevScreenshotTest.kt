package dev.ccm.orrery.remote.feature.testdev

import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.testdev.ui.TestDevScreen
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
abstract class TestDevShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private val h = TestDevHarness()

    @After
    fun tearDown() = Dispatchers.resetMain()

    protected fun shoot(dark: Boolean) {
        val vm = h.vm()
        rule.setContent { OrreryTheme(darkTheme = dark) { TestDevScreen(vm, onBack = {}, onOpenLog = {}) } }
        h.settle(rule)
        rule.onNodeWithTag("qd-shot-d1").performClick()
        h.settle(rule)
        rule.onRoot().captureRoboImage("src/test/screenshots/testdev_page_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h1100dp-xxhdpi")
class TestDevShotsEnTest : TestDevShots("en") {
    @Test fun light() = shoot(false)

    @Test fun dark() = shoot(true)
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h1100dp-xxhdpi")
class TestDevShotsViTest : TestDevShots("vi") {
    @Test fun light() = shoot(false)
}

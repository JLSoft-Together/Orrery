package dev.ccm.orrery.remote.feature.home.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class HomeShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(name: String, dark: Boolean, state: HomeUiState) = shoot(name, dark) {
        HomeScreen(state, Taps().actions(), nowMillis = { NOW })
    }

    protected fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { content() } }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/home_${name}_${mode}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class HomeScreenshotEnTest : HomeShots("en") {
    @Test fun emptyLight() = shoot("empty", false, emptyState())
    @Test fun emptyDark() = shoot("empty", true, emptyState())
    @Test fun machinesLight() = shoot("machines", false, twoMachinesState())
    @Test fun machinesDark() = shoot("machines", true, twoMachinesState())
    @Test fun loadingLight() = shoot("loading", false, HomeUiState.Loading)
    @Test fun offlineLight() = shoot("offline", false, offlineState())
    @Test fun offlineDark() = shoot("offline", true, offlineState())
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h900dp-xxhdpi")
class HomeScreenshotViTest : HomeShots("vi") {
    @Test fun machinesLight() = shoot("machines", false, twoMachinesState())
    @Test fun offlineLight() = shoot("offline", false, offlineState())
}

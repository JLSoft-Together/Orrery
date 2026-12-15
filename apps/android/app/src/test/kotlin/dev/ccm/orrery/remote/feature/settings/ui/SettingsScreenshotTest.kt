package dev.ccm.orrery.remote.feature.settings.ui

import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.settings.api.SettingsExtras
import dev.ccm.orrery.remote.feature.settings.domain.LookPrefs
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class SettingsShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(name: String, dark: Boolean, state: SettingsUiState) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { SettingsScreen(state, Taps().actions(), SettingsExtras(), "4.1.1") } }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/settings_${name}_${mode}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h1400dp-xxhdpi")
class SettingsScreenshotEnTest : SettingsShots("en") {
    @Test fun mainLight() = shoot("main", false, fullState())
    @Test fun mainDark() = shoot("main", true, fullState(LookPrefs(theme = "dark", textScale = 1.15f)))
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h1400dp-xxhdpi")
class SettingsScreenshotViTest : SettingsShots("vi") {
    @Test fun mainLight() = shoot("main", false, fullState(LookPrefs(language = "vi")))
    @Test fun mainDark() = shoot("main", true, fullState(LookPrefs(language = "vi", theme = "dark")))
}

package dev.ccm.orrery.remote.feature.sleep

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.sleep.domain.SleepConfig
import dev.ccm.orrery.remote.feature.sleep.ui.SleepTile
import dev.ccm.orrery.remote.feature.sleep.ui.minuteLabel
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class SleepShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(dark: Boolean, config: SleepConfig, name: String) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Column(Modifier.fillMaxSize().background(Orrery.colors.canvas).padding(16.dp)) { SleepTile(config, {}, is24 = true) }
            }
        }
        rule.mainClock.advanceTimeBy(300)
        rule.onRoot().captureRoboImage("src/test/screenshots/sleep_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class SleepShotsEnTest : SleepShots("en") {
    @Test fun onDark() = shoot(true, SleepConfig(enabled = true, keepWaiting = true), "on")

    @Test fun offLight() = shoot(false, SleepConfig(), "off")
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class SleepShotsViTest : SleepShots("vi") {
    @Test fun onLight() = shoot(false, SleepConfig(enabled = true), "on")
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class SleepTileTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun switchesToggleAndRowsAppearWhenEnabled() {
        var config by mutableStateOf(SleepConfig())
        rule.setContent { OrreryTheme(darkTheme = true) { SleepTile(config, { config = it }, is24 = true) } }
        rule.onNodeWithTag("sleep-start").assertDoesNotExist()
        rule.onNodeWithTag("sleep-switch").performClick()
        rule.onNodeWithTag("sleep-start").assertExists()
        rule.onNodeWithTag("sleep-keep-error").performClick()
        assertEquals(SleepConfig(enabled = true, keepError = true), config)
    }

    @Test
    fun minuteLabelFormats() {
        assertEquals("23:00", minuteLabel(23 * 60, true))
        assertEquals("11:00 PM", minuteLabel(23 * 60, false))
        assertEquals("12:05 AM", minuteLabel(5, false))
    }
}

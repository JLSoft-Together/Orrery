package dev.ccm.orrery.remote.feature.push

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.push.domain.PushState
import dev.ccm.orrery.remote.feature.push.ui.PushActions
import dev.ccm.orrery.remote.feature.push.ui.PushSettings
import dev.ccm.orrery.remote.feature.push.ui.PushUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private val onState = PushState(enabled = true, configured = true, usable = true, muted = setOf("error"))

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class PushSettingsTest {
    @get:Rule
    val rule = createComposeRule()

    private val log = mutableListOf<String>()
    private val actions = PushActions(
        { log += "on$it" },
        { g, on -> log += "$g$on" },
        { log += "content$it" },
        { log += "ask" },
        { log += "pause" },
        { log += "cancel" },
        { log += "resume" },
    )

    @Test
    fun notConfiguredShowsHintOnly() {
        rule.setContent { OrreryTheme(darkTheme = true) { PushSettings(PushUi(PushState()), actions) } }
        rule.onNodeWithTag("push-not-set-up").assertExists()
        assertTrue(rule.onAllNodes(hasTestTag("push-switch")).fetchSemanticsNodes().isEmpty())
    }

    @Test
    fun enabledRoutesGroupsContentAndPause() {
        rule.setContent { OrreryTheme(darkTheme = true) { PushSettings(PushUi(onState), actions) } }
        rule.onNodeWithTag("push-group-error").performClick()
        rule.onNodeWithTag("push-group-done").performClick()
        rule.onNodeWithTag("push-content").performClick()
        rule.onNodeWithTag("push-pause").performClick()
        rule.onNodeWithTag("push-switch").performClick()
        assertEquals(listOf("errortrue", "donefalse", "contentfalse", "ask", "onfalse"), log)
    }

    @Test
    fun pausedRowResumes() {
        rule.setContent { OrreryTheme(darkTheme = true) { PushSettings(PushUi(onState, pausedLabel = "14:30"), actions) } }
        rule.onNodeWithTag("push-resume").performClick()
        assertEquals(listOf("resume"), log)
    }
}

abstract class PushShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(dark: Boolean, ui: PushUi, name: String) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Column(Modifier.fillMaxSize().background(Orrery.colors.canvas).padding(16.dp)) {
                    PushSettings(ui, PushActions({}, { _, _ -> }, {}, {}, {}, {}, {}))
                }
            }
        }
        rule.mainClock.advanceTimeBy(600)
        rule.onRoot().captureRoboImage("src/test/screenshots/push_${name}_${if (dark) "dark" else "light"}_$suffix.png")
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class PushShotsEnTest : PushShots("en") {
    @Test fun onDark() = shoot(true, PushUi(onState), "settings")

    @Test fun onLight() = shoot(false, PushUi(onState, pausedLabel = "14:30", note = R.string.push_denied), "settings_paused")

    @Test fun notSetUp() = shoot(true, PushUi(PushState()), "not_set_up")
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h900dp-xxhdpi")
class PushShotsViTest : PushShots("vi") {
    @Test fun onLight() = shoot(false, PushUi(onState), "settings")
}

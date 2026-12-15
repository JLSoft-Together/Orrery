package dev.ccm.orrery.remote.feature.monitor

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.prefs.ViewMode
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorActions
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorScreen
import dev.ccm.orrery.remote.feature.monitor.ui.SessionDetailScreen
import dev.ccm.orrery.remote.feature.monitor.ui.SubagentTimelineStrip
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class MonitorShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(name: String, dark: Boolean, height: Int = 780, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Box(Modifier.width(360.dp).height(height.dp)) { content() }
            }
        }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/monitor_${name}_${mode}_$suffix.png")
    }

    protected val noActions = MonitorActions({}, {}, {}, {}, {}, {}, {})
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h780dp-xxhdpi")
class MonitorScreenshotEnTest : MonitorShots("en") {
    @Test fun tabLight() = shoot("tab", false) { MonitorScreen(scenarioState(), NOW, noActions) }

    @Test fun tabDark() = shoot("tab", true) { MonitorScreen(scenarioState(), NOW, noActions) }

    @Test fun groupedDark() = shoot("grouped", true) { MonitorScreen(scenarioState(mode = ViewMode.Alternate), NOW, noActions) }

    @Test fun loadFailedLight() = shoot("loadfailed", false) { MonitorScreen(scenarioState(sessions = null).copy(loadFailed = true), NOW, noActions) }

    @Test fun detailLight() = shoot("detail", false, height = 1100) {
        SessionDetailScreen(scenarioDetail("t-a"), onBack = {}, onOpenTerminal = {}, onAskRename = {}, onSubmitRename = {}, onDismissRename = {})
    }

    @Test fun timelineLight() = shoot("timeline", false, height = 220) {
        SubagentTimelineStrip(scenarioSnapshot(), "t-a", NOW, live = false, initiallyOpen = true)
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h780dp-xxhdpi")
class MonitorScreenshotViTest : MonitorShots("vi") {
    @Test fun tabLight() = shoot("tab", false) { MonitorScreen(scenarioState(), NOW, noActions) }
}

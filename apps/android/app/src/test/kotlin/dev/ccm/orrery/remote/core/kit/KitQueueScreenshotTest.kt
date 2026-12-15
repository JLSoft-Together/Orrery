package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.Snooze
import androidx.compose.material.icons.outlined.TaskAlt
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeLeft
import androidx.compose.ui.test.swipeRight
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class KitQueueScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    private fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { Column(Modifier.background(Orrery.colors.canvas).padding(16.dp)) { content() } } }
        rule.mainClock.advanceTimeBy(500)
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_${name}_${if (dark) "dark" else "light"}_en.png")
    }

    @Composable
    private fun Gallery() {
        OrreryPill(label = "2 more waiting", onClick = {}, onHide = {}, hideDescription = "Hide")
        OrreryNote(Icons.Rounded.Schedule, "Sending: Yes, run it", Orrery.colors.accentInk)
        OrreryNote(Icons.Outlined.TaskAlt, "Sent", Orrery.colors.done)
        OrreryNote(Icons.Rounded.Snooze, "Snoozed for 15 minutes", Orrery.colors.waiting)
    }

    @Test fun queueLight() = shoot("queue", false) { Gallery() }

    @Test fun queueDark() = shoot("queue", true) { Gallery() }

    @Test
    fun swipeBoxTriggersTheMatchingActionAndSpringsBack() {
        val calls = mutableListOf<String>()
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                SwipeActionBox(
                    start = SwipeAction("Snooze", Icons.Rounded.Snooze, Orrery.colors.waiting) { calls += "start" },
                    end = SwipeAction("Skip", Icons.Rounded.SkipNext, Orrery.colors.inkMuted) { calls += "end" },
                    modifier = Modifier.fillMaxWidth().height(120.dp).testTag("box"),
                ) { Text("card") }
            }
        }
        rule.onNodeWithTag("box").performTouchInput { swipeLeft() }
        rule.waitForIdle()
        rule.onNodeWithTag("box").performTouchInput { swipeRight() }
        rule.waitForIdle()
        assertEquals(listOf("end", "start"), calls)
    }

    @Test
    fun pillClicksReachTheRightCallbacks() {
        val calls = mutableListOf<String>()
        rule.setContent { OrreryTheme(darkTheme = false) { OrreryPill("2 more", { calls += "open" }, { calls += "hide" }, "Hide") } }
        rule.onNodeWithTag("pill-open").performClick()
        rule.onNodeWithTag("pill-hide").performClick()
        assertEquals(listOf("open", "hide"), calls)
    }
}


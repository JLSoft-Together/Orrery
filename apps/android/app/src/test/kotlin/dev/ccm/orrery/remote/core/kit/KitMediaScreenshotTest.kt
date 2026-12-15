package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.AddAPhoto
import androidx.compose.material.icons.outlined.MicNone
import androidx.compose.material.icons.outlined.SmartToy
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.longClick
import androidx.compose.ui.platform.testTag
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
@Config(sdk = [35], qualifiers = "w360dp-h360dp-xxhdpi")
class KitMediaScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    @Composable
    private fun gallery() {
        Column(Modifier.background(Orrery.colors.surface).padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            OrreryCheckRow("Write the tests", checked = false, onChange = {})
            OrreryCheckRow("Ship it", checked = true, onChange = {}, badge = Icons.Outlined.SmartToy, badgeDescription = "agent")
            OrreryCheckRow("Read only row", checked = false, onChange = null)
            OrreryCheckRow("Read only done", checked = true, onChange = null)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OrreryRoundButton(Icons.Outlined.AddAPhoto, "photo", {})
                OrreryRoundButton(Icons.Outlined.AddAPhoto, "busy", {}, busy = true)
                OrreryHoldButton(Icons.Outlined.MicNone, "mic", active = false, enabled = true, onTap = {}, onHoldStart = {}, onHoldEnd = {})
                OrreryHoldButton(Icons.Rounded.Mic, "live", active = true, enabled = true, onTap = {}, onHoldStart = {}, onHoldEnd = {})
                OrreryHoldButton(Icons.Outlined.MicNone, "off", active = false, enabled = false, onTap = {}, onHoldStart = {}, onHoldEnd = {})
            }
        }
    }

    private fun shoot(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { gallery() } }
        rule.mainClock.advanceTimeBy(500)
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_media_${if (dark) "dark" else "light"}_en.png")
    }

    @Test fun light() = shoot(false)

    @Test fun dark() = shoot(true)

    @Test
    fun holdButtonReportsHoldStartThenEndAndTapSeparately() {
        val events = mutableListOf<String>()
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                OrreryHoldButton(
                    Icons.Outlined.MicNone,
                    "mic",
                    active = false,
                    enabled = true,
                    onTap = { events += "tap" },
                    onHoldStart = { events += "start" },
                    onHoldEnd = { events += "end" },
                    modifier = Modifier.testTag("hold"),
                )
            }
        }
        rule.onNodeWithTag("hold").performTouchInput { longClick() }
        rule.waitForIdle()
        assertEquals(listOf("start", "end"), events)
    }
}

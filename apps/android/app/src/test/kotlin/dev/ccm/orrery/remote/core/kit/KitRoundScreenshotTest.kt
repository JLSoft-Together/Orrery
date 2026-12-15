package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.Stop
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@Composable
private fun RoundSection() {
    Row(Modifier.padding(16.dp)) {
        OrreryRoundButton(Icons.Rounded.Add, "add", onClick = {})
        OrreryRoundButton(Icons.Rounded.ArrowUpward, "send", onClick = {}, tone = RoundTone.Accent, modifier = Modifier.padding(start = 8.dp))
        OrreryRoundButton(Icons.Rounded.ArrowUpward, "send off", onClick = null, tone = RoundTone.Accent, modifier = Modifier.padding(start = 8.dp))
        OrreryRoundButton(Icons.Rounded.Stop, "stop", onClick = {}, tone = RoundTone.Ink, modifier = Modifier.padding(start = 8.dp))
        OrreryRing(72, "ring", Modifier.padding(start = 16.dp))
        OrreryRing(91, "ring warn", Modifier.padding(start = 8.dp))
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h120dp-xxhdpi")
class KitRoundScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    private fun shoot(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent { GalleryFrame(dark) { RoundSection() } }
        rule.mainClock.advanceTimeBy(500)
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_round_${if (dark) "dark" else "light"}_en.png")
    }

    @Test fun roundLight() = shoot(false)

    @Test fun roundDark() = shoot(true)
}

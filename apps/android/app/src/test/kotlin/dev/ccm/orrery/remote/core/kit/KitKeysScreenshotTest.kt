package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.KeyboardReturn
import androidx.compose.material.icons.rounded.LinkOff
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

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h220dp-xxhdpi")
class KitKeysScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    private fun shoot(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            GalleryFrame(dark) {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        KeyCap("esc", onClick = {}, label = "Esc", modifier = Modifier.width(44.dp))
                        KeyCap("ctrl", onClick = {}, label = "Ctrl", state = KeyCapState.Armed, toggle = true, modifier = Modifier.width(48.dp))
                        KeyCap("alt", onClick = {}, label = "Alt", state = KeyCapState.Locked, toggle = true, modifier = Modifier.width(44.dp))
                        KeyCap("tab", onClick = null, label = "Tab", modifier = Modifier.width(44.dp))
                        KeyCap("enter", onClick = {}, icon = Icons.AutoMirrored.Rounded.KeyboardReturn, modifier = Modifier.width(44.dp))
                    }
                    FloatingNotice(Icons.Rounded.LinkOff, "Only 4 terminals can be watched at once. Close one first.")
                }
            }
        }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_keys_${mode}_en.png")
    }

    @Test fun keysLight() = shoot(false)

    @Test fun keysDark() = shoot(true)
}

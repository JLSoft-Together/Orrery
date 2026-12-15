package dev.ccm.orrery.remote.feature.media

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.AddAPhoto
import androidx.compose.material.icons.outlined.MicNone
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.kit.OrreryHoldButton
import dev.ccm.orrery.remote.core.kit.OrreryRoundButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.chat.ui.ChatComposer
import dev.ccm.orrery.remote.feature.chat.ui.ComposerActions
import dev.ccm.orrery.remote.feature.chat.ui.ComposerSlots
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h400dp-xxhdpi")
class MediaScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    @Composable
    private fun screen(busy: Boolean) {
        Column(Modifier.fillMaxSize().background(Orrery.colors.canvas), verticalArrangement = androidx.compose.foundation.layout.Arrangement.Bottom) {
            ChatComposer(
                hint = "Message Claude",
                enabled = true,
                working = false,
                actions = ComposerActions({ _, _ -> }, {}, onPlus = {}),
                initial = "Fix the layout in /w/api/.orrery/inbox/20260101-000000.jpg ",
                slots = ComposerSlots(
                    leading = {
                        OrreryRoundButton(Icons.Outlined.AddAPhoto, "photo", {}, Modifier.padding(bottom = 6.dp), busy = busy)
                    },
                    trailing = {
                        OrreryHoldButton(Icons.Outlined.MicNone, "mic", active = false, enabled = true, onTap = {}, onHoldStart = {}, onHoldEnd = {}, modifier = Modifier.padding(bottom = 6.dp))
                    },
                ),
            )
        }
    }

    private fun shoot(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { screen(busy = false) } }
        rule.mainClock.advanceTimeBy(500)
        rule.onRoot().captureRoboImage("src/test/screenshots/media_composer_${if (dark) "dark" else "light"}_en.png")
    }

    @Test fun light() = shoot(false)

    @Test fun dark() = shoot(true)
}

package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@Composable
fun BarsSection() {
    val colors = Orrery.colors
    OrreryProgressBar(0.54f, colors.working)
    OrreryProgressBar(0.72f, colors.waiting)
    OrreryProgressBar(0.93f, colors.error)
    Spacer(Modifier.height(4.dp))
    OrreryTrackBar(0f, 0.5f, colors.done)
    OrreryTrackBar(0.3f, 0.6f, colors.working)
    OrreryTrackBar(0.98f, 0.01f, colors.error)
    OrreryDivider()
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h300dp-xxhdpi")
class KitBarsScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    private fun shoot(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent { GalleryFrame(dark) { Column { BarsSection() } } }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_bars_${mode}_en.png")
    }

    @Test fun barsLight() = shoot(false)

    @Test fun barsDark() = shoot(true)
}

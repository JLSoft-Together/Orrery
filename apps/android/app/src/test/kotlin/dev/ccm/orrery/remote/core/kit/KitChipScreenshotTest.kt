package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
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
@Config(sdk = [35], qualifiers = "w360dp-h320dp-xxhdpi")
class KitChipScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    @Composable
    private fun gallery() {
        Column(Modifier.background(Orrery.colors.surface).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            OrreryFilterChip("Default", selected = false, onClick = {})
            OrreryFilterChip("Selected", selected = true, onClick = {})
            OrreryFilterChip("Disabled", selected = false, onClick = {}, enabled = false)
            OrreryFilterChip(
                "New prompt",
                selected = false,
                onClick = {},
                leading = { Icon(Icons.Rounded.Add, contentDescription = null, tint = Orrery.colors.accentInk) },
            )
            OrreryFilterChip("A very long chip label that has to be cut at the max width", selected = false, onClick = {}, modifier = Modifier.widthIn(max = 220.dp))
        }
    }

    private fun shoot(dark: Boolean) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { gallery() } }
        rule.mainClock.advanceTimeBy(500)
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_chip_${if (dark) "dark" else "light"}_en.png")
    }

    @Test fun light() = shoot(false)

    @Test fun dark() = shoot(true)

    @Test
    fun clickAndLongClickAreSeparateAndDisabledIsInert() {
        val log = mutableListOf<String>()
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                Column {
                    OrreryFilterChip("A", selected = false, onClick = { log += "click" }, onLongClick = { log += "long" }, modifier = Modifier.testTag("a"))
                    OrreryFilterChip("B", selected = false, onClick = { log += "b" }, enabled = false, modifier = Modifier.testTag("b"))
                }
            }
        }
        rule.onNodeWithTag("a").performClick()
        rule.onNodeWithTag("a").performTouchInput { longClick() }
        rule.onNodeWithTag("b").performClick()
        assertEquals(listOf("click", "long"), log)
    }
}

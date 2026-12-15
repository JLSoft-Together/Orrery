package dev.ccm.orrery.remote.core.kit

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Inbox
import androidx.compose.material.icons.outlined.Public
import androidx.compose.material.icons.outlined.SpaceDashboard
import androidx.compose.material.icons.rounded.Inbox
import androidx.compose.material.icons.rounded.Public
import androidx.compose.material.icons.rounded.SpaceDashboard
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private val Tabs = listOf(
    NavTab("a", Icons.Outlined.SpaceDashboard, Icons.Rounded.SpaceDashboard, "Workspace"),
    NavTab("b", Icons.Outlined.Public, Icons.Rounded.Public, "Monitor", badge = 2),
    NavTab("c", Icons.Outlined.Inbox, Icons.Rounded.Inbox, "Inbox", badge = 120),
    NavTab("d", Icons.Rounded.Tune, Icons.Rounded.Tune, "Settings", dot = true),
)

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class KitNavScreenshotTest {
    @get:Rule
    val rule = createComposeRule()

    private fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { content() } }
        rule.mainClock.advanceTimeBy(500)
        rule.onRoot().captureRoboImage("src/test/screenshots/kit_${name}_${if (dark) "dark" else "light"}_en.png")
    }

    @Test fun navLight() = shoot("nav", false) { OrreryNavSuite(Tabs, 1, {}) { Text("content") } }

    @Test fun navDark() = shoot("nav", true) { OrreryNavSuite(Tabs, 0, {}) { Text("content") } }

    @Test fun toastWithAction() = shoot("toast", false) {
        OrreryToastContent("Mac mini: cannot reach the computer.", actionLabel = "Retry")
    }

    @Test
    fun navSelectionReportsIndex() {
        var picked = -1
        rule.setContent { OrreryTheme(darkTheme = false) { OrreryNavSuite(Tabs, 0, { picked = it }) { Text("x") } } }
        rule.onNodeWithTag("nav-c").performClick()
        assertEquals(2, picked)
    }
}

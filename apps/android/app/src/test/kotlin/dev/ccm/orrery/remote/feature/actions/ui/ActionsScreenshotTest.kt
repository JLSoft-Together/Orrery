package dev.ccm.orrery.remote.feature.actions.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class ActionShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(name: String, dark: Boolean, content: @Composable () -> Unit) {
        rule.setContent {
            OrreryTheme(darkTheme = dark) {
                Box(Modifier.background(Orrery.colors.canvas).padding(16.dp)) { content() }
            }
        }
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/actions_${name}_${mode}_$suffix.png")
    }

    @Composable
    protected fun stop() = StopPromptContent("Refactor auth", {}, {})

    @Composable
    protected fun danger() = DangerConfirmContent("git push origin main --force", """\bgit\s+push\b.*\s(?:-f|--force)""", {}, {})
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class ActionShotsEnTest : ActionShots("en") {
    @Test fun stopLight() = shoot("stop_prompt", false) { stop() }

    @Test fun stopDark() = shoot("stop_prompt", true) { stop() }

    @Test fun dangerLight() = shoot("danger", false) { danger() }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class ActionShotsViTest : ActionShots("vi") {
    @Test fun dangerLight() = shoot("danger", false) { danger() }
}

package dev.ccm.orrery.remote.feature.quickcmd

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryDialogContent
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.prompts.domain.SavedPrompt
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickAsk
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickBar
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickBarActions
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickAskFields
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickSheetActions
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickSheetBody
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class QuickShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    private val commands = listOf(
        SavedPrompt("q1", "Pull", "git pull origin {branch}", kind = "command"),
        SavedPrompt("q2", "Open file", "code {file}", kind = "command"),
        SavedPrompt("q3", "Run tests with a very long title", "./gradlew test", kind = "command"),
    )

    protected fun shoot(dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { content() } }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/quickcmd_${mode}_$suffix.png")
    }

    @Composable
    protected fun screen() {
        val ask = QuickAsk(commands[1], listOf("file"), mapOf("file" to "app/Main.kt"))
        val sheet = QuickSheetActions({}, {}, {}, {}, {})
        Column(Modifier.fillMaxSize().background(Orrery.colors.surface).padding(12.dp)) {
            QuickBar(commands, setOf("q1", "q3"), true, QuickBarActions({}, {}))
            QuickSheetBody(commands, setOf("q1"), true, sheet)
            OrreryDialogContent(
                title = stringResource(R.string.quick_ask_title),
                body = ask.command.title,
                modifier = Modifier.padding(top = 8.dp),
                content = { QuickAskFields(ask) { _, _ -> } },
                actions = { OrreryButton(label = stringResource(R.string.quick_ask_send), onClick = {}, expand = false) },
            )
        }
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class QuickShotsEnTest : QuickShots("en") {
    @Test fun light() = shoot(false) { screen() }

    @Test fun dark() = shoot(true) { screen() }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class QuickShotsViTest : QuickShots("vi") {
    @Test fun light() = shoot(false) { screen() }
}

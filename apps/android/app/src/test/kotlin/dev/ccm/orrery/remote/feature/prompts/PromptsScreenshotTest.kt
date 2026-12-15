package dev.ccm.orrery.remote.feature.prompts

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import com.github.takahirom.roborazzi.captureRoboImage
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.prompts.domain.PromptList
import dev.ccm.orrery.remote.feature.prompts.domain.SavedPrompt
import dev.ccm.orrery.remote.feature.prompts.ui.PromptEditorBody
import dev.ccm.orrery.remote.feature.prompts.ui.PromptStripActions
import dev.ccm.orrery.remote.feature.prompts.ui.PromptStripContent
import dev.ccm.orrery.remote.feature.prompts.ui.PromptsStatus
import dev.ccm.orrery.remote.feature.prompts.ui.PromptsUi
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

abstract class PromptsShots(private val suffix: String) {
    @get:Rule
    val rule = createComposeRule()

    protected fun shoot(dark: Boolean, content: @Composable () -> Unit) {
        rule.mainClock.autoAdvance = false
        rule.setContent { OrreryTheme(darkTheme = dark) { content() } }
        rule.mainClock.advanceTimeBy(500)
        val mode = if (dark) "dark" else "light"
        rule.onRoot().captureRoboImage("src/test/screenshots/prompts_${mode}_$suffix.png")
    }

    @Composable
    protected fun screen() {
        val ui = PromptsUi(
            available = true,
            status = PromptsStatus.Ready,
            list = PromptList(
                items = listOf(
                    SavedPrompt("p1", "Review", "Review the diff"),
                    SavedPrompt("p2", "Run the tests", "Run the tests", local = true),
                    SavedPrompt("p3", "A very long prompt title that must be cut", "x"),
                ),
                hidden = 2,
            ),
            canWrite = true,
        )
        Column(Modifier.fillMaxSize().background(Orrery.colors.surface).padding(12.dp)) {
            PromptStripContent(ui, true, PromptStripActions({}, {}, {}, {}))
            PromptEditorBody(
                prompt = SavedPrompt("p1", "Review", "Review {project} and list risks\nthen summarize", scope = "/w/api"),
                root = "/w/api",
                onSave = { null },
                onDone = {},
            )
        }
    }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class PromptsShotsEnTest : PromptsShots("en") {
    @Test fun light() = shoot(false) { screen() }

    @Test fun dark() = shoot(true) { screen() }
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "vi-w360dp-h640dp-xxhdpi")
class PromptsShotsViTest : PromptsShots("vi") {
    @Test fun light() = shoot(false) { screen() }
}

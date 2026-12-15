package dev.ccm.orrery.remote.feature.quickcmd

import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.prompts.FakePromptsSource
import dev.ccm.orrery.remote.feature.prompts.listReply
import dev.ccm.orrery.remote.feature.prompts.okReply
import dev.ccm.orrery.remote.feature.prompts.promptJson
import dev.ccm.orrery.remote.feature.prompts.ui.PromptsViewModel
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickCmdHost
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickCmdViewModel
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class QuickCmdUiTest {
    @get:Rule
    val rule = createComposeRule()

    private val sent = mutableListOf<String>()
    private val toasts = mutableListOf<UiText>()
    private val pins = MemoryPins()

    private fun show(role: String = "full", enabled: Boolean = true, branch: String? = "main"): FakePromptsSource {
        val source = FakePromptsSource(role)
        val items = listOf(
            promptJson("q1", "Pull", "git pull origin {branch}", extra = mapOf("kind" to JsonPrimitive("command"))),
            promptJson("q2", "Open", "code {file}", extra = mapOf("kind" to JsonPrimitive("command"))),
            promptJson("p1", "Review", "Review the diff"),
        )
        source.commandsFake.responder = { type, _ -> if (type == "prompts.list") listReply(items) else okReply() }
        val prompts = PromptsViewModel("m", "pane", source)
        val quick = QuickCmdViewModel("m", pins)
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                QuickCmdHost(prompts, quick, "/w/api", branch, enabled, { sent += it; true }, { toasts += it }, Modifier)
            }
        }
        rule.waitForIdle()
        return source
    }

    @Test
    fun pinnedChipSendsTheExpandedCommandInOneTap() {
        pins.write("m", setOf("q1"))
        show()
        rule.onNodeWithTag("quick-chip-q1").performClick()
        assertEquals(listOf("git pull origin main"), sent)
    }

    @Test
    fun plainPromptsNeverAppearAsCommands() {
        show()
        rule.onNodeWithTag("quick-open").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("quick-row-q1").assertIsDisplayed()
        rule.onNodeWithTag("quick-row-q2").assertIsDisplayed()
        assertTrue(rule.onAllNodes(hasTestTag("quick-row-p1")).fetchSemanticsNodes().isEmpty())
    }

    @Test
    fun rowTapAsksForMissingValueThenSends() {
        show()
        rule.onNodeWithTag("quick-open").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("quick-row-q2").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("quick-ask-send").assertIsNotEnabled()
        rule.onNodeWithTag("quick-var-file").performTextInput("a.kt")
        rule.waitForIdle()
        rule.onNodeWithTag("quick-ask-send").performClick()
        rule.waitForIdle()
        assertEquals(listOf("code a.kt"), sent)
    }

    @Test
    fun cancelOnTheAskSendsNothing() {
        show()
        rule.onNodeWithTag("quick-open").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("quick-row-q2").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("quick-ask-cancel").performClick()
        rule.waitForIdle()
        assertTrue(sent.isEmpty())
    }

    @Test
    fun pinButtonPinsAndTheChipAppears() {
        show()
        rule.onNodeWithTag("quick-open").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("quick-pin-q2").performClick()
        rule.waitForIdle()
        assertEquals(setOf("q2"), pins.state.value["m"])
    }

    @Test
    fun viewRoleCannotAddOrManageButCanStillOpenTheSheet() {
        val source = show(role = "view")
        rule.onNodeWithTag("quick-open").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("quick-add").performClick()
        rule.waitForIdle()
        assertTrue(source.commandsFake.of("prompts.save").isEmpty())
        assertTrue(rule.onAllNodes(hasTestTag("prompt-title")).fetchSemanticsNodes().isEmpty())
        assertTrue(toasts.isNotEmpty())
    }

    @Test
    fun addingACommandSavesItWithKindCommand() {
        val source = show()
        rule.onNodeWithTag("quick-open").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("quick-add").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("prompt-title").performTextInput("Status")
        rule.onNodeWithTag("prompt-body").performTextInput("git status")
        rule.onNodeWithTag("prompt-save").performClick()
        rule.waitForIdle()
        val fields = source.commandsFake.of("prompts.save").single().second!!
        assertEquals("command", (fields["kind"] as JsonPrimitive).content)
    }
}

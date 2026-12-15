package dev.ccm.orrery.remote.feature.prompts

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.longClick
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.chat.ui.ComposerActions
import dev.ccm.orrery.remote.feature.chat.ui.ComposerSlots
import dev.ccm.orrery.remote.feature.chat.ui.ChatComposer
import dev.ccm.orrery.remote.feature.prompts.ui.PromptsViewModel
import dev.ccm.orrery.remote.feature.prompts.ui.PromptStrip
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
class PromptsStripUiTest {
    @get:Rule
    val rule = createComposeRule()

    private val toasts = mutableListOf<UiText>()
    private val sent = mutableListOf<String>()

    private fun show(
        items: List<kotlinx.serialization.json.JsonObject> = listOf(
            promptJson("p1", "Review", "Review {project}", text = "Review api"),
            promptJson("p2", "Tests", "Run the tests"),
        ),
        cap: Boolean = true,
        role: String = "full",
        hidden: Int = 0,
        source: FakePromptsSource = FakePromptsSource(role, cap),
    ): FakePromptsSource {
        source.commandsFake.responder = { type, _ -> if (type == "prompts.list") listReply(items, hidden = hidden) else okReply() }
        val vm = PromptsViewModel("m", "a", source)
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                ChatComposer(
                    hint = "Message",
                    enabled = true,
                    working = false,
                    actions = ComposerActions({ text, _ -> sent += text }, {}),
                    slots = ComposerSlots(
                        prompts = { insert ->
                            PromptStrip(vm, "/w/api", enabled = true, onInsert = insert, onToast = { toasts += it })
                        },
                    ),
                )
            }
        }
        rule.waitForIdle()
        return source
    }

    @Test
    fun chipsAppearForADesktopWithTheCap() {
        show(hidden = 2)
        rule.onNodeWithTag("prompt-strip").assertIsDisplayed()
        rule.onNodeWithTag("prompt-chip-p1").assertIsDisplayed()
        rule.onNodeWithTag("prompt-chip-p2").assertIsDisplayed()
        rule.onNodeWithTag("prompt-add").assertIsDisplayed()
        rule.onNodeWithText("2 on the computer only").assertIsDisplayed()
    }

    @Test
    fun anOldDesktopWithoutTheCapShowsNoStripAndAsksNothing() {
        val source = show(cap = false)
        assertTrue(rule.onAllNodes(hasTestTag("prompt-strip")).fetchSemanticsNodes().isEmpty())
        assertTrue(source.commandsFake.calls.none { it.first.startsWith("prompts.") })
    }

    @Test
    fun aTapPutsTheFilledTextAtTheCursorAndNeverSends() {
        show()
        rule.onNodeWithTag("chat-input").performTextInput("please ")
        rule.onNodeWithTag("prompt-chip-p1").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("chat-input").assertTextContains("please Review api")
        rule.onNodeWithTag("prompt-chip-p2").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("chat-input").assertTextContains("please Review api Run the tests")
        assertTrue(sent.isEmpty())
    }

    @Test
    fun aPromptWithUnknownVariablesIsInsertedAsWrittenAndSaysSo() {
        show(items = listOf(promptJson("m", "Branch", "on {branch}", missing = listOf("branch"))))
        rule.onNodeWithTag("prompt-chip-m").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("chat-input").assertTextContains("on {branch}")
        assertEquals(listOf<UiText>(UiText.Res(R.string.prompts_missing, listOf("branch"))), toasts)
        assertTrue(sent.isEmpty())
    }

    @Test
    fun aPromptThatDoesNotFitIsRefusedAndTheDraftIsKept() {
        show(items = listOf(promptJson("big", "Big", "y".repeat(300))))
        rule.onNodeWithTag("chat-input").performTextInput("x".repeat(1900))
        rule.onNodeWithTag("prompt-chip-big").performClick()
        rule.waitForIdle()
        assertEquals(listOf<UiText>(UiText.Res(R.string.prompts_too_long)), toasts)
        assertTrue(rule.onAllNodes(hasTestTag("chat-input")).fetchSemanticsNodes().isNotEmpty())
    }

    @Test
    fun longPressThenEditSavesTheRawBodyWithTheSameId() {
        val source = show()
        rule.onNodeWithTag("prompt-chip-p1").performTouchInput { longClick() }
        rule.waitForIdle()
        rule.onNodeWithTag("prompt-action-edit").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("prompt-body").assertTextContains("Review {project}")
        rule.onNodeWithTag("prompt-save").performClick()
        rule.waitUntil(2_000) { source.commandsFake.of("prompts.save").isNotEmpty() }
        val fields = source.commandsFake.of("prompts.save").single().second!!
        assertEquals(JsonPrimitive("p1"), fields["promptId"])
        assertEquals(JsonPrimitive("Review {project}"), fields["body"])
        assertEquals(JsonPrimitive("all"), fields["scope"])
    }

    @Test
    fun longPressThenDeleteAsksFirstAndThenDeletes() {
        val source = show()
        rule.onNodeWithTag("prompt-chip-p2").performTouchInput { longClick() }
        rule.waitForIdle()
        rule.onNodeWithTag("prompt-action-delete").performClick()
        rule.waitForIdle()
        assertTrue(source.commandsFake.of("prompts.delete").isEmpty())
        rule.onNodeWithTag("orrery-dialog-confirm").performClick()
        rule.waitUntil(2_000) { source.commandsFake.of("prompts.delete").isNotEmpty() }
        assertEquals(JsonPrimitive("p2"), source.commandsFake.of("prompts.delete").single().second!!["promptId"])
    }

    @Test
    fun plusAddsAPromptForThisProject() {
        val source = show()
        rule.onNodeWithTag("prompt-add").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("prompt-save").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("prompt-error").assertIsDisplayed()
        assertTrue(source.commandsFake.of("prompts.save").isEmpty())
        rule.onNodeWithTag("prompt-title").performTextInput("Fix")
        rule.onNodeWithTag("prompt-body").performTextInput("Fix it")
        rule.onNodeWithTag("prompt-scope-here").performClick()
        rule.onNodeWithTag("prompt-save").performClick()
        rule.waitUntil(2_000) { source.commandsFake.of("prompts.save").isNotEmpty() }
        val fields = source.commandsFake.of("prompts.save").single().second!!
        assertEquals(JsonPrimitive("Fix"), fields["title"])
        assertEquals(JsonPrimitive("/w/api"), fields["scope"])
    }

    @Test
    fun aDeskErrorStaysInTheSheet() {
        val source = FakePromptsSource()
        show(source = source)
        source.commandsFake.responder = { type, _ -> if (type == "prompts.list") listReply(emptyList()) else deskError("secret") }
        rule.onNodeWithTag("prompt-add").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("prompt-title").performTextInput("Env")
        rule.onNodeWithTag("prompt-body").performTextInput("API_KEY=abc")
        rule.onNodeWithTag("prompt-save").performClick()
        rule.waitUntil(2_000) { source.commandsFake.of("prompts.save").isNotEmpty() }
        rule.waitForIdle()
        rule.onNodeWithText("This looks like it holds a secret. Keep it on the computer.").assertIsDisplayed()
        rule.onNodeWithTag("prompt-save").assertIsDisplayed()
    }

    @Test
    fun viewRoleToastsInsteadOfOpeningTheEditor() {
        show(role = "chat")
        rule.onNodeWithTag("prompt-add").performClick()
        rule.waitForIdle()
        assertEquals(listOf<UiText>(UiText.Res(R.string.role_need_full)), toasts)
        assertTrue(rule.onAllNodes(hasTestTag("prompt-save")).fetchSemanticsNodes().isEmpty())
    }
}

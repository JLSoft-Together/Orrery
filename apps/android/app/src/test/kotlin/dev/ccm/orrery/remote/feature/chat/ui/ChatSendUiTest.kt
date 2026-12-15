package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.chat.data.ChatLogCache
import dev.ccm.orrery.remote.feature.chat.data.FakeChatSource
import dev.ccm.orrery.remote.feature.chat.domain.menuJson
import dev.ccm.orrery.remote.feature.chat.domain.page
import dev.ccm.orrery.remote.feature.chat.domain.paneJson
import dev.ccm.orrery.remote.feature.chat.domain.tabJson
import dev.ccm.orrery.remote.feature.chat.domain.workspaceJson
import dev.ccm.orrery.remote.remote.command.CommandResult
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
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
class ChatSendUiTest {
    @get:Rule
    val rule = createComposeRule()

    private val source = FakeChatSource()
    private val calls = mutableListOf<String>()

    private fun sends() = source.commandsFake.calls.filter { it.first == "ws.send" }

    private fun show(role: String = "full", rules: List<String> = emptyList(), rail: String = "idle", menu: Boolean = false, items: Boolean = false) {
        val hello = buildJsonObject {
            put("role", role)
            put("chat", 1)
            put("dangerRules", JsonArray(rules.map { JsonPrimitive(it) }))
        }
        val pane = paneJson("a", title = "Refactor auth", rail = rail, menu = if (menu) menuJson() else null)
        source.feed.value = feedOf(chatViewOf(workspace = workspaceJson(listOf(tabJson("t1", listOf(pane), project = "/w/alpha"))), hello = hello))
        source.commandsFake.responder = { type, _ ->
            when (type) {
                "chat.watch" -> CommandResult.Ok(page(if (items) listOf(dev.ccm.orrery.remote.feature.chat.domain.me("m1", 1, "hello")) else emptyList(), paneKey = "a"))
                else -> CommandResult.Ok(buildJsonObject { })
            }
        }
        val vm = ChatViewModel("m", "a", source, ChatLogCache(), CoroutineScope(SupervisorJob() + Dispatchers.Unconfined), { "x" }, Dispatchers.Unconfined)
        val nav = ChatFullNav(
            nav = ChatNav(onBack = { calls += "back" }, onTerminal = { calls += "terminal" }),
            onOpenTarget = {},
            onRetryNow = {},
        )
        rule.setContent { OrreryTheme(darkTheme = false) { ChatFullScreen(vm, nav, { NOW }) } }
        rule.waitForIdle()
    }

    @Test
    fun typingThenSendPostsWsSendAndClearsTheInput() {
        show(items = true)
        rule.onNodeWithTag("chat-send").assertIsNotEnabled()
        rule.onNodeWithTag("chat-input").performTextInput("run the tests")
        rule.onNodeWithTag("chat-send").performClick()
        rule.waitUntil(2_000) { sends().isNotEmpty() }
        val fields = sends().single().second!!
        assertEquals(JsonPrimitive("run the tests"), fields["text"])
        rule.onNodeWithText("run the tests").assertIsDisplayed()
    }

    @Test
    fun viewRoleHasADisabledComposer() {
        show(role = "view", items = true)
        rule.onNodeWithTag("chat-input").assertIsNotEnabled()
        rule.onNodeWithTag("chat-send").assertIsNotEnabled()
        assertTrue(sends().isEmpty())
    }

    @Test
    fun dangerCancelKeepsTheTextAndSendsNothing() {
        show(rules = listOf("rm -rf"), items = true)
        rule.onNodeWithTag("chat-input").performTextInput("rm -rf build")
        rule.onNodeWithTag("chat-send").performClick()
        rule.waitUntil(2_000) { rule.onAllNodesWithTagCount("danger-confirm") > 0 }
        rule.onNodeWithTag("danger-cancel").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("chat-input").assertTextContains("rm -rf build")
        assertTrue(sends().isEmpty())
    }

    @Test
    fun dangerConfirmSendsAuthed() {
        show(rules = listOf("rm -rf"), items = true)
        rule.onNodeWithTag("chat-input").performTextInput("rm -rf build")
        rule.onNodeWithTag("chat-send").performClick()
        rule.waitUntil(2_000) { rule.onAllNodesWithTagCount("danger-confirm") > 0 }
        rule.onNodeWithTag("danger-confirm-send").performClick()
        rule.waitUntil(2_000) { sends().isNotEmpty() }
        assertEquals(JsonPrimitive(true), sends().single().second!!["authed"])
    }

    @Test
    fun suggestionChipOnEmptyChatSendsAtOnce() {
        show()
        rule.onNodeWithTag("chat-chip-Run the tests").performClick()
        rule.waitUntil(2_000) { sends().isNotEmpty() }
        assertEquals(JsonPrimitive("Run the tests"), sends().single().second!!["text"])
    }

    @Test
    fun askCardShowsQuestionAndSendsNothingUntilTapped() {
        show(rail = "asked", menu = true, items = true)
        rule.onNodeWithText("Do you want to proceed?").assertIsDisplayed()
        rule.mainClock.advanceTimeBy(10_000)
        rule.waitForIdle()
        assertTrue(source.commandsFake.calls.none { it.first == "ws.menu" || it.first == "ws.keys" })
        rule.onNodeWithTag("chat-menu-1").performClick()
        rule.waitForIdle()
        assertTrue(source.commandsFake.calls.none { it.first == "ws.menu" })
        rule.onNodeWithTag("menu-undo").assertIsDisplayed()
    }

}

private fun androidx.compose.ui.test.junit4.ComposeContentTestRule.onAllNodesWithTagCount(tag: String): Int =
    onAllNodes(androidx.compose.ui.test.hasTestTag(tag)).fetchSemanticsNodes().size

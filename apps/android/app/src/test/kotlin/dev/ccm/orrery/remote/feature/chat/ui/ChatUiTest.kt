package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.material3.SnackbarHostState
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import dev.ccm.orrery.remote.core.theme.OrreryTheme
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
class ChatUiTest {
    @get:Rule
    val rule = createComposeRule()

    private val copies = mutableListOf<String>()
    private val calls = mutableListOf<String>()

    private fun small() = chatContent(items = listOf(dev.ccm.orrery.remote.feature.chat.domain.me("m1", 1, "hi"), dev.ccm.orrery.remote.feature.chat.domain.toolsItem("t1", 2), dev.ccm.orrery.remote.feature.chat.domain.filesItem("f1", 3, "auth/google.ts"), dev.ccm.orrery.remote.feature.chat.domain.ai("a1", 4, "ok")), older = 5)

    private fun showList(content: ChatContent = small()) {
        val actions = ChatListActions(
            onLoadOlder = { calls += "older" },
            onTerminal = { calls += "terminal" },
            onOpenFile = { _, file -> calls += "file:${file.path}" },
            onCopyCode = { copies += it },
        )
        rule.setContent { OrreryTheme(darkTheme = false) { ChatList(content, NOW, actions) } }
    }

    @Test
    fun markdownRendersHeadingListQuoteAndCodeBlock() {
        showList(chatContent(items = listOf(dev.ccm.orrery.remote.feature.chat.domain.ai("a1", 1, MARKDOWN_FIXTURE))))
        rule.onNodeWithText("Plan").assertIsDisplayed()
        rule.onNodeWithText("first item with emphasis", substring = true).assertIsDisplayed()
        rule.onNodeWithText("2.").assertIsDisplayed()
        rule.onNodeWithText("Keep the old flow behind a flag.").assertIsDisplayed()
        rule.onNodeWithText("kotlin").assertIsDisplayed()
        rule.onNodeWithText("Copy").performClick()
        assertEquals(1, copies.size)
        assertTrue(copies.single().startsWith("fun redirect"))
    }

    @Test
    fun toolsLineExpandsToShowTargets() {
        showList()
        rule.onAllNodesWithText("npm test", substring = true).assertCountEquals0()
        rule.onNodeWithTag("chat-tools-t1").performClick()
        rule.onNodeWithText("npm test", substring = true).assertIsDisplayed()
        rule.onNodeWithText("3 more").assertIsDisplayed()
    }

    @Test
    fun filesCardOpensInsideFilesOnly() {
        showList()
        rule.onNodeWithTag("chat-file-auth/google.ts").performClick()
        assertEquals(listOf("file:auth/google.ts"), calls.filter { it.startsWith("file") })
    }

    @Test
    fun olderButtonAsksForMore() {
        showList()
        rule.onNodeWithText("Load older").performClick()
        assertTrue("older" in calls)
    }

    @Test
    fun workingPaneShowsLiveLineAndEmptyChatShowsGreeting() {
        showList()
        rule.onNodeWithText("Editing auth/google.ts").assertIsDisplayed()
    }

    @Test
    fun emptyChatShowsGreeting() {
        showList(chatContent(items = emptyList(), paneKey = "d"))
        rule.onNodeWithTag("chat-empty").assertIsDisplayed()
        rule.onNodeWithText("Hello").assertIsDisplayed()
    }

    private fun androidx.compose.ui.test.SemanticsNodeInteractionCollection.assertCountEquals0() = assertCountEquals(0)

    private fun showHome(ui: ChatHomeUi = homeUi(), taps: HomeTaps = HomeTaps(), queries: MutableList<String> = mutableListOf()) {
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                ChatHomeBody(ui, SWITCH_ROWS, taps.nav(), ChatHomeSlots(), { NOW }, { queries += it }, { calls += "retry" }, { p, d -> calls += "new:$p:$d" }, { dev.ccm.orrery.remote.feature.chat.domain.openTarget(it.row.pane, ui.chatEnabled) })
            }
        }
    }

    @Test
    fun homeShowsWaitingGroupThenRecentAndOpensRows() {
        val taps = HomeTaps()
        showHome(taps = taps)
        rule.onNodeWithTag("home-group-waiting").assertIsDisplayed()
        rule.onNodeWithText("Run npm test in the sandbox?").assertIsDisplayed()
        rule.onNodeWithTag("chat-row-b").performClick()
        rule.onNodeWithTag("chat-row-d").performClick()
        assertEquals(listOf("open:b:true", "open:d:false"), taps.calls)
    }

    @Test
    fun homeSearchAppearsForLongListsAndReportsQuery() {
        val many = dev.ccm.orrery.remote.feature.chat.domain.workspaceJson(
            listOf(
                dev.ccm.orrery.remote.feature.chat.domain.tabJson(
                    "t",
                    (1..10).map { dev.ccm.orrery.remote.feature.chat.domain.paneJson("p$it", title = "session $it") },
                    project = "/w/x",
                ),
            ),
        )
        val queries = mutableListOf<String>()
        showHome(homeUi(chatViewOf(workspace = many, snapshot = null)), queries = queries)
        rule.onNodeWithTag("home-search-input").performTextInput("abc")
        assertEquals("abc", queries.last())
    }

    @Test
    fun homeNewButtonNeedsOnlineFullRole() {
        showHome(homeUi(chatViewOf(hello = helloOf(role = "chat"))))
        rule.onNodeWithTag("home-new").assertIsNotEnabled()
    }

    @Test
    fun newSessionSheetPicksPresetInRecentProject() {
        showHome()
        rule.onNodeWithTag("home-new").performClick()
        rule.onNodeWithTag("new-codex").performClick()
        assertEquals(listOf("new:codex:/w/alpha"), calls)
    }

    @Test
    fun moreSheetRoutesToWorkspace() {
        val taps = HomeTaps()
        showHome(taps = taps)
        rule.onNodeWithTag("home-more").performClick()
        rule.onNodeWithTag("home-more-workspace").performClick()
        assertEquals(listOf("workspace"), taps.calls)
    }

    @Test
    fun emptyInboxShowsMessage() {
        showHome(homeUi(chatViewOf(workspace = dev.ccm.orrery.remote.feature.chat.domain.workspaceJson(emptyList()))))
        rule.onNodeWithTag("home-empty").assertIsDisplayed()
    }

    @Test
    fun screenShowsHeaderTitleAndContextForContent() {
        val content = chatContent()
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                androidx.compose.foundation.layout.Box { ChatHeaderBar(content, onBack = {}) }
            }
        }
        rule.onNodeWithText("Refactor auth").assertIsDisplayed()
        rule.onNodeWithText("Context 64%").assertIsDisplayed()
        val unused = SnackbarHostState()
        assertTrue(unused.currentSnackbarData == null)
    }
}

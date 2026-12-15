package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.swipeLeft
import androidx.compose.ui.test.performTouchInput
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.data.ReviewBoard
import dev.ccm.orrery.remote.feature.viewers.domain.diff.reviewKey
import dev.ccm.orrery.remote.feature.viewers.entryJson
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.statusJson
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesScreen
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.DiffPagerScreen
import dev.ccm.orrery.remote.feature.viewers.ui.diff.DiffPanelViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.DiffScreen
import dev.ccm.orrery.remote.feature.viewers.ui.diff.ReviewViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.gitDiffRequest
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

const val DIFF_A = "@@ -1,3 +1,3 @@\n keep\n-old line\n+new line\n tail\n"
const val DIFF_B = "@@ -1,2 +1,3 @@\n head\n+added line\n end\n"

@OptIn(ExperimentalCoroutinesApi::class)
class DiffHarness {
    val scheduler = TestCoroutineScheduler()
    val dispatcher = StandardTestDispatcher(scheduler)
    private val scope = TestScope(dispatcher)
    val source = FakeViewerSource(scope.backgroundScope)
    val drafts = ChatDrafts()
    val board = ReviewBoard(reviewKey("m", ROOT), MemorySecureKv(), scope.backgroundScope)

    init {
        Dispatchers.setMain(dispatcher)
        source.commands.on("git.status") {
            okReply(statusJson(entryJson("lib/a.kt", "M", "."), entryJson("lib/b.kt", ".", "M"), entryJson("c.kt", "?", "?", "untracked")))
        }
        source.commands.on("git.diff") { f ->
            val path = (f!!["path"] as kotlinx.serialization.json.JsonPrimitive).content
            okReply(buildJsonObject { put("text", if (path == "lib/b.kt") DIFF_B else DIFF_A) })
        }
    }

    fun changes() = ChangesViewModel("m", ROOT, source)

    fun panel(path: String = "lib/a.kt") = DiffPanelViewModel("m", gitDiffRequest(ROOT, path), source, work = dispatcher)

    fun review() = ReviewViewModel("m", ROOT, source, board, drafts) { it.toString() }

    fun settle(rule: androidx.compose.ui.test.junit4.ComposeContentTestRule) {
        scheduler.runCurrent()
        rule.waitForIdle()
        scheduler.runCurrent()
        rule.waitForIdle()
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class DiffScreensTest {
    @get:Rule
    val rule = createComposeRule()

    private val h = DiffHarness()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun show(content: @Composable () -> Unit) {
        rule.setContent { OrreryTheme(darkTheme = false) { content() } }
        h.settle(rule)
    }

    @Test
    fun aNoteOnALineIsKeptButNotSentUntilTheOwnerPressesSend() {
        val review = h.review()
        show { DiffScreen(h.panel(), review, onBack = {}, onOpenChat = {}) }
        rule.onNodeWithTag("diff-added").assertIsDisplayed()
        rule.onNodeWithTag("diff-line-n2").performClick()
        h.settle(rule)
        rule.onNodeWithTag("review-input").performTextInput("rename this")
        rule.onNodeWithTag("review-save").performClick()
        h.settle(rule)
        rule.onNodeWithTag("review-count").assertTextEquals("1 comment")
        assertEquals(1, review.draft.value.count)
        assertEquals(0, h.source.commands.count("ws.send"))
        assertEquals(null, h.drafts.peek("m", "p1"))
    }

    @Test
    fun changesListStagedFirstAndOpenTheDiffAtTheRightIndex() {
        var opened: Pair<List<String>, Int>? = null
        show { ChangesScreen(h.changes(), h.review(), onBack = {}, onOpenDiff = { paths, index -> opened = paths to index }, onOpenChat = {}) }
        rule.onNodeWithTag("changes-branch").assertIsDisplayed()
        rule.onNodeWithTag("changes-row-lib/b.kt").performClick()
        assertEquals(listOf("lib/a.kt", "lib/b.kt", "c.kt"), opened!!.first)
        assertEquals(1, opened!!.second)
    }

    @Test
    fun cleanTreeShowsTheEmptyState() {
        h.source.commands.on("git.status") { okReply(statusJson()) }
        show { ChangesScreen(h.changes(), h.review(), onBack = {}, onOpenDiff = { _, _ -> }, onOpenChat = {}) }
        rule.onAllNodesWithTag("changes-row-lib/a.kt").assertCountEquals(0)
        rule.onNodeWithTag("changes-branch").assertIsDisplayed()
    }

    @Test
    fun pagerShowsPageCountAndTogglesTheReviewedMark() {
        val review = h.review()
        show {
            DiffPagerScreen(
                paths = listOf("lib/a.kt", "lib/b.kt"),
                initial = 0,
                review = review,
                panelFor = { path -> androidx.compose.runtime.remember(path) { h.panel(path) } },
                onBack = {},
                onOpenChat = {},
            )
        }
        rule.onNodeWithTag("review-page").assertTextEquals("1 of 2")
        rule.onNodeWithTag("review-seen").performClick()
        h.settle(rule)
        assertTrue("lib/a.kt" in review.draft.value.reviewed)
        rule.onNodeWithTag("review-pages").performTouchInput { swipeLeft() }
        h.settle(rule)
        rule.onNodeWithTag("review-page").assertTextEquals("2 of 2")
    }
}

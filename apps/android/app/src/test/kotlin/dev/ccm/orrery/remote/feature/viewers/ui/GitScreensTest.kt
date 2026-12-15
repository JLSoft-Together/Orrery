package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.viewers.FakeViewerSource
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.data.ReviewBoard
import dev.ccm.orrery.remote.feature.viewers.domain.diff.reviewKey
import dev.ccm.orrery.remote.feature.viewers.domain.git.CommitFile
import dev.ccm.orrery.remote.feature.viewers.domain.git.LogCommit
import dev.ccm.orrery.remote.feature.viewers.entryJson
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.roleHello
import dev.ccm.orrery.remote.feature.viewers.statusJson
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesScreen
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.ReviewViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.git.BranchesScreen
import dev.ccm.orrery.remote.feature.viewers.ui.git.BranchesViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.git.CommitScreen
import dev.ccm.orrery.remote.feature.viewers.ui.git.CommitViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.git.LogScreen
import dev.ccm.orrery.remote.feature.viewers.ui.git.LogViewModel
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
class GitHarness(role: String = "full") {
    val scheduler = TestCoroutineScheduler()
    val dispatcher = StandardTestDispatcher(scheduler)
    private val scope = TestScope(dispatcher)
    val source = FakeViewerSource(scope.backgroundScope)
    val board = ReviewBoard(reviewKey("m", ROOT), MemorySecureKv(), scope.backgroundScope)

    init {
        Dispatchers.setMain(dispatcher)
        source.view.value = MachineView(hello = roleHello(role))
        source.commands.on("git.status") {
            okReply(statusJson(entryJson("lib/a.kt", "M", "."), entryJson("lib/b.kt", ".", "M"), entryJson("c.kt", "?", "?", "untracked")))
        }
        source.commands.on("log.page") {
            okReply(
                logPageJson(
                    false,
                    commitJson("a1b2c3d4e5", "Add commit bar to the changes screen"),
                    commitJson("b2c3d4e5f6", "Merge branch 'feat/log'", "p1", "p2"),
                    commitJson("c3d4e5f6a7", "Initial commit"),
                ),
            )
        }
        source.commands.on("log.refs") { okReply(refsJson()) }
        source.commands.on("branch.push-preview") { okReply(previewJson()) }
        source.commands.on("log.commit") {
            okReply(
                buildJsonObject {
                    put("hash", "a1b2c3d4e5")
                    put("author", "Ann")
                    put("message", "Add commit bar to the changes screen")
                    put("authorTime", 1_700_000_000)
                    put(
                        "files",
                        buildJsonArray {
                            add(buildJsonObject { put("path", "app/ui/ChangesScreen.kt"); put("kind", "modified"); put("added", 42); put("removed", 7) })
                            add(buildJsonObject { put("path", "app/ui/CommitBar.kt"); put("kind", "added"); put("added", 80); put("removed", 0) })
                            add(buildJsonObject { put("path", "assets/logo.png"); put("kind", "modified"); put("binary", true) })
                        },
                    )
                },
            )
        }
    }

    fun changes() = ChangesViewModel("m", ROOT, source)

    fun review() = ReviewViewModel("m", ROOT, source, board, ChatDrafts()) { it.toString() }

    fun log() = LogViewModel("m", ROOT, source)

    fun branches() = BranchesViewModel("m", ROOT, source)

    fun commit() = CommitViewModel("m", ROOT, "a1b2c3d4e5", source)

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
class GitScreensTest {
    @get:Rule
    val rule = createComposeRule()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun show(h: GitHarness, content: @Composable () -> Unit) {
        rule.setContent { OrreryTheme(darkTheme = false) { content() } }
        h.settle(rule)
    }

    @Test
    fun discardAsksFirstAndOnlyTheConfirmButtonSendsIt() {
        val h = GitHarness()
        val vm = h.changes()
        show(h) { ChangesScreen(vm, h.review(), onBack = {}, onOpenDiff = { _, _ -> }, onOpenChat = {}) }
        rule.onNodeWithTag("changes-discard-lib/b.kt").performClick()
        h.settle(rule)
        rule.onNodeWithTag("orrery-dialog-confirm").assertIsDisplayed()
        assertEquals(0, h.source.commands.count("git.discard"))
        rule.onNodeWithTag("orrery-dialog-cancel").performClick()
        h.settle(rule)
        assertEquals(0, h.source.commands.count("git.discard"))
        assertNull(vm.pendingDiscard.value)
        rule.onNodeWithTag("changes-discard-lib/b.kt").performClick()
        h.settle(rule)
        rule.onNodeWithTag("orrery-dialog-confirm").performClick()
        h.settle(rule)
        assertEquals("lib/b.kt", (h.source.commands.fieldsOf("git.discard")!!["path"] as JsonPrimitive).content)
    }

    @Test
    fun stageButtonStagesAndUnstageAllUnstages() {
        val h = GitHarness()
        show(h) { ChangesScreen(h.changes(), h.review(), onBack = {}, onOpenDiff = { _, _ -> }, onOpenChat = {}) }
        rule.onNodeWithTag("changes-stage-lib/b.kt").performClick()
        h.settle(rule)
        assertEquals(1, h.source.commands.count("git.stage"))
        rule.onNodeWithTag("changes-unstage-all").performClick()
        h.settle(rule)
        val paths = h.source.commands.fieldsOf("git.unstage")!!["paths"] as JsonArray
        assertEquals(listOf("lib/a.kt"), paths.map { (it as JsonPrimitive).content })
    }

    @Test
    fun commitButtonSendsTheTypedMessage() {
        val h = GitHarness()
        val vm = h.changes()
        show(h) { ChangesScreen(vm, h.review(), onBack = {}, onOpenDiff = { _, _ -> }, onOpenChat = {}) }
        rule.onNodeWithTag("commit-button").assertIsNotEnabled()
        rule.onNodeWithTag("commit-message").performTextInput("ship it")
        h.settle(rule)
        rule.onNodeWithTag("commit-button").performClick()
        h.settle(rule)
        assertEquals("ship it", (h.source.commands.fieldsOf("git.commit")!!["message"] as JsonPrimitive).content)
    }

    @Test
    fun chatRoleSeesDisabledCommitControls() {
        val h = GitHarness(role = "chat")
        val vm = h.changes()
        show(h) { ChangesScreen(vm, h.review(), onBack = {}, onOpenDiff = { _, _ -> }, onOpenChat = {}) }
        rule.onNodeWithTag("commit-message").assertIsNotEnabled()
        rule.onNodeWithTag("commit-button").assertIsNotEnabled()
        rule.onNodeWithTag("changes-stage-lib/b.kt").assertIsNotEnabled()
        rule.onNodeWithTag("changes-stage-all").assertIsNotEnabled()
    }

    @Test
    fun logListsCommitsAndOpensTheTappedOne() {
        val h = GitHarness()
        var opened: LogCommit? = null
        var branches = 0
        val vm = h.log()
        show(h) { LogScreen(vm, onBack = {}, onOpenCommit = { opened = it }, onOpenBranches = { branches++ }) }
        rule.onNodeWithText("Initial commit").assertIsDisplayed()
        rule.onNodeWithTag("commit-b2c3d4e5f6").performClick()
        assertEquals("b2c3d4e5f6", opened!!.hash)
        rule.onNodeWithTag("open-branches").performClick()
        assertEquals(1, branches)
    }

    @Test
    fun commitDetailOpensTextFilesButNotBinaryOnes() {
        val h = GitHarness()
        var opened: CommitFile? = null
        val vm = h.commit()
        show(h) { CommitScreen(vm, onBack = {}, onOpenFile = { opened = it }) }
        rule.onNodeWithTag("commit-message-text").assertTextContains("Add commit bar", substring = true)
        rule.onNodeWithTag("commit-file-assets/logo.png").performClick()
        assertNull(opened)
        rule.onNodeWithTag("commit-file-app/ui/CommitBar.kt").performClick()
        assertEquals("app/ui/CommitBar.kt", opened!!.path)
    }

    @Test
    fun pushOpensAPreviewDialogAndOnlyPushSendsIt() {
        val h = GitHarness()
        val vm = h.branches()
        show(h) { BranchesScreen(vm, onBack = {}) }
        rule.onNodeWithTag("branch-menu-main").performClick()
        h.settle(rule)
        rule.onNodeWithTag("branch-push-main").performClick()
        h.settle(rule)
        rule.onNodeWithTag("push-target").assertTextContains("origin/main", substring = true)
        assertEquals(0, h.source.commands.count("branch.push"))
        rule.onNodeWithTag("push-cancel").performClick()
        h.settle(rule)
        assertEquals(0, h.source.commands.count("branch.push"))
        rule.onNodeWithTag("branch-menu-main").performClick()
        h.settle(rule)
        rule.onNodeWithTag("branch-push-main").performClick()
        h.settle(rule)
        rule.onNodeWithTag("push-go").performClick()
        h.settle(rule)
        assertEquals(1, h.source.commands.count("branch.push"))
    }

    @Test
    fun deleteBranchAsksBeforeSending() {
        val h = GitHarness()
        val vm = h.branches()
        show(h) { BranchesScreen(vm, onBack = {}) }
        rule.onNodeWithTag("branch-menu-feat").performClick()
        h.settle(rule)
        rule.onNodeWithTag("branch-delete-feat").performClick()
        h.settle(rule)
        assertEquals(0, h.source.commands.count("branch.delete"))
        rule.onNodeWithTag("orrery-dialog-confirm").performClick()
        h.settle(rule)
        assertEquals(1, h.source.commands.count("branch.delete"))
    }

    @Test
    fun newBranchDialogCreatesFromTheTypedName() {
        val h = GitHarness()
        val vm = h.branches()
        show(h) { BranchesScreen(vm, onBack = {}) }
        rule.onNodeWithTag("branch-create").performClick()
        h.settle(rule)
        rule.onNodeWithTag("new-branch-go").assertIsNotEnabled()
        rule.onNodeWithTag("new-branch-name").performTextInput("topic")
        h.settle(rule)
        rule.onNodeWithTag("new-branch-go").performClick()
        h.settle(rule)
        assertEquals("topic", (h.source.commands.fieldsOf("branch.create")!!["name"] as JsonPrimitive).content)
    }

    @Test
    fun viewRoleCannotOpenTheBranchMenuOrFetch() {
        val h = GitHarness(role = "view")
        val vm = h.branches()
        show(h) { BranchesScreen(vm, onBack = {}) }
        rule.onNodeWithTag("branch-menu-main").assertIsNotEnabled()
        rule.onNodeWithTag("branch-fetch").assertIsNotEnabled()
        rule.onNodeWithTag("branch-create").assertIsNotEnabled()
    }
}

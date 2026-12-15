package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.assertCountEquals
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.cmdFail
import dev.ccm.orrery.remote.feature.viewers.dataFail
import dev.ccm.orrery.remote.feature.viewers.dirJson
import dev.ccm.orrery.remote.feature.viewers.fileJson
import dev.ccm.orrery.remote.feature.viewers.okReply
import dev.ccm.orrery.remote.feature.viewers.roleHello
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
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

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class ViewerScreensTest {
    @get:Rule
    val rule = createComposeRule()

    private val h = ViewerHarness()
    private val opened = mutableListOf<String>()
    private var backs = 0

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun settle(millis: Long = 0) {
        if (millis > 0) h.scheduler.advanceTimeBy(millis)
        h.scheduler.runCurrent()
        rule.waitForIdle()
        h.scheduler.runCurrent()
        rule.waitForIdle()
    }

    private fun showExplorer() {
        Dispatchers.setMain(h.dispatcher)
        val vm = h.explorer()
        rule.setContent { OrreryTheme(darkTheme = false) { ExplorerScreen(vm, onBack = { backs++ }, onOpenFile = { opened += it }) } }
        settle()
    }

    private fun showFile(line: Int? = null) {
        Dispatchers.setMain(h.dispatcher)
        val vm = h.file(line)
        rule.setContent { OrreryTheme(darkTheme = false) { FileScreen(vm, onBack = { backs++ }) } }
        settle()
    }

    @Test
    fun explorerListsRowsMarksGitStateAndOpensAFile() {
        showExplorer()
        rule.onNodeWithText("lib").assertIsDisplayed()
        rule.onNodeWithText("main.dart").assertIsDisplayed()
        rule.onNodeWithTag("explorer-mark-main.dart", useUnmergedTree = true).assertIsDisplayed()
        rule.onAllNodesWithText("a.dart").assertCountEquals(0)
        rule.onNodeWithTag("explorer-row-lib").performClick()
        settle()
        rule.onNodeWithText("a.dart").assertIsDisplayed()
        rule.onNodeWithTag("explorer-mark-a.dart", useUnmergedTree = true).assertIsDisplayed()
        rule.onNodeWithTag("explorer-row-main.dart").performClick()
        assertEquals(listOf("$ROOT\\main.dart"), opened)
    }

    @Test
    fun explorerWatchesWhileOpen() {
        showExplorer()
        assertTrue(h.source.commands.types().containsAll(listOf("fs.watch", "git.watch")))
    }

    @Test
    fun explorerSearchRanksFilesAndOpensTheHit() {
        showExplorer()
        rule.onNodeWithTag("explorer-search-button").performClick()
        settle()
        rule.onNodeWithTag("explorer-search").performTextInput("tabpage")
        settle()
        rule.onNodeWithTag("explorer-hit-lib/ui/tab_page.dart").assertIsDisplayed()
        rule.onNodeWithTag("explorer-hit-lib/ui/tab_page.dart").performClick()
        assertEquals(listOf("$ROOT\\lib\\ui\\tab_page.dart"), opened.map { it.replace('/', '\\') })
    }

    @Test
    fun explorerSearchWithoutMatchesSaysSo() {
        showExplorer()
        rule.onNodeWithTag("explorer-search-button").performClick()
        settle()
        rule.onNodeWithText("Type part of a file name or path.").assertIsDisplayed()
        rule.onNodeWithTag("explorer-search").performTextInput("zzzz")
        settle()
        rule.onNodeWithText("No matches").assertIsDisplayed()
    }

    @Test
    fun explorerRootErrorRetriesInPlace() {
        var fail = true
        h.source.commands.on("fs.list") { if (fail) cmdFail("timeout") else okReply(JsonArray(listOf(dirJson("x.txt", "$ROOT\\x.txt", false)))) }
        showExplorer()
        rule.onNodeWithText("The computer did not answer in time.").assertIsDisplayed()
        fail = false
        rule.onNodeWithText("Retry").performClick()
        settle()
        rule.onNodeWithText("x.txt").assertIsDisplayed()
    }

    @Test
    fun explorerSearchFileListErrorOffersRetry() {
        var fail = true
        h.source.commands.on("fs.files") { if (fail) cmdFail("timeout") else okReply(buildJsonObject { put("files", JsonArray(listOf(JsonPrimitive("a/b.kt")))) }) }
        showExplorer()
        rule.onNodeWithTag("explorer-search-button").performClick()
        settle()
        rule.onNodeWithText("The computer did not answer in time.").assertIsDisplayed()
        fail = false
        rule.onNodeWithText("Retry").performClick()
        settle()
        rule.onNodeWithTag("explorer-search").performTextInput("b.kt")
        settle()
        rule.onNodeWithTag("explorer-hit-a/b.kt").assertIsDisplayed()
    }

    @Test
    fun fileScreenShowsNameCodeFooterAndReadOnlyChip() {
        showFile()
        rule.onNodeWithText("main.dart").assertIsDisplayed()
        rule.onNodeWithTag("file-path").assertIsDisplayed()
        rule.onNodeWithTag("code-view").assertIsDisplayed()
        rule.onNodeWithTag("file-footer").assertIsDisplayed()
        rule.onNodeWithText("Saved").assertIsDisplayed()
        rule.onNodeWithTag("file-edit").assertIsEnabled()
    }

    @Test
    fun fileTooLargeShowsNoticeWithoutEdit() {
        h.source.commands.on("fs.read") { okReply(buildJsonObject { put("kind", "too-large"); put("path", "x"); put("size", 3_000_000); put("mtimeMs", 1) }) }
        showFile()
        rule.onNodeWithTag("file-notice").assertIsDisplayed()
        rule.onNodeWithText("File is 2.9 MB, too large to open here.").assertIsDisplayed()
        rule.onAllNodesWithText("Edit").assertCountEquals(0)
    }

    @Test
    fun fileReadErrorRetriesInPlace() {
        var fail = true
        h.source.commands.on("fs.read") { if (fail) cmdFail("limit") else okReply(fileJson("hello")) }
        showFile()
        rule.onNodeWithTag("file-error").assertIsDisplayed()
        rule.onNodeWithText("This file is too large for the phone.").assertIsDisplayed()
        fail = false
        rule.onNodeWithText("Retry").performClick()
        settle()
        rule.onNodeWithTag("code-view").assertIsDisplayed()
    }

    @Test
    fun editThenSaveWritesWithBase() {
        showFile()
        rule.onNodeWithTag("file-edit").performClick()
        settle()
        rule.onNodeWithTag("file-editor").performTextReplacement("changed")
        settle()
        rule.onNodeWithTag("file-save").assertIsEnabled()
        rule.onNodeWithTag("file-save").performClick()
        settle()
        val write = h.source.commands.fieldsOf("fs.write")!!
        assertEquals("100", (write["base"] as JsonPrimitive).content)
        assertEquals("changed", (write["text"] as JsonPrimitive).content)
        rule.onNodeWithTag("file-edit").assertIsDisplayed()
    }

    @Test
    fun saveStaysDisabledUntilTextChanges() {
        showFile()
        rule.onNodeWithTag("file-edit").performClick()
        settle()
        rule.onNodeWithTag("file-save").assertIsNotEnabled()
    }

    @Test
    fun conflictOnSaveShowsBannerAndKeepsEditor() {
        h.source.commands.on("fs.write") { dataFail("conflict") }
        showFile()
        rule.onNodeWithTag("file-edit").performClick()
        settle()
        rule.onNodeWithTag("file-editor").performTextReplacement("mine")
        settle()
        rule.onNodeWithTag("file-save").performClick()
        settle()
        rule.onNodeWithTag("conflict-banner").assertIsDisplayed()
        rule.onNodeWithTag("file-editor").assertIsDisplayed()
        rule.onNodeWithTag("conflict-reload").performClick()
        settle()
        rule.onNodeWithTag("code-view").assertIsDisplayed()
    }

    @Test
    fun viewRoleCannotEdit() {
        h.source.view.value = MachineView(hello = roleHello("view"))
        showFile()
        rule.onNodeWithTag("file-edit").assertIsNotEnabled()
    }

    @Test
    fun codeViewFindStepsThroughMatches() {
        showFile()
        rule.onNodeWithTag("find-field").performTextInput("name")
        settle()
        rule.onNodeWithTag("find-count").assertIsDisplayed()
        rule.onNodeWithText("1/3").assertIsDisplayed()
        rule.onNodeWithContentDescription("Next match").performClick()
        settle()
        rule.onNodeWithText("2/3").assertIsDisplayed()
        rule.onNodeWithContentDescription("Previous match").performClick()
        rule.onNodeWithContentDescription("Previous match").performClick()
        settle()
        rule.onNodeWithText("3/3").assertIsDisplayed()
    }

    @Test
    fun codeViewFindWithoutHitsSaysNoMatches() {
        showFile()
        rule.onNodeWithTag("find-field").performTextInput("qqqq")
        settle()
        rule.onNodeWithText("No matches").assertIsDisplayed()
    }

    @Test
    fun fileOpensAtRequestedLine() {
        showFile(line = 9)
        rule.onNodeWithText("const limit = 42;", substring = true).assertIsDisplayed()
    }
}

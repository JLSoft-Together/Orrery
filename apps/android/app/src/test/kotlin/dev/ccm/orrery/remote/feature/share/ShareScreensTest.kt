package dev.ccm.orrery.remote.feature.share

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.share.api.ShareInbox
import dev.ccm.orrery.remote.feature.share.domain.RawShare
import dev.ccm.orrery.remote.feature.share.domain.classifyShare
import dev.ccm.orrery.remote.feature.share.ui.ShareOpen
import dev.ccm.orrery.remote.feature.share.ui.ShareScreen
import dev.ccm.orrery.remote.feature.share.ui.ShareViewModel
import dev.ccm.orrery.remote.remote.link.LinkStatus
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
class ShareHarness(raw: RawShare, machines: List<dev.ccm.orrery.remote.feature.share.data.ShareMachine> = listOf(shareMachine("m1"), shareMachine("m2", LinkStatus.Offline))) {
    val scheduler = TestCoroutineScheduler()
    val source = FakeShareSource(machines)
    val upload = FakeUpload()
    val drafts = ChatDrafts()
    private val inbox = ShareInbox()
    private val token: Long

    init {
        Dispatchers.setMain(StandardTestDispatcher(scheduler))
        inbox.offer(classifyShare(raw))
        token = inbox.pending.value!!.token
    }

    fun vm() = ShareViewModel(token, inbox, source, upload, drafts)

    fun settle(rule: ComposeContentTestRule) {
        scheduler.runCurrent()
        rule.waitForIdle()
        scheduler.runCurrent()
        rule.waitForIdle()
    }
}

const val LONG_TEXT = "Build failed in :app:compileDebugKotlin\nerror: unresolved reference 'Foo'\nat Main.kt:12\napi_key = abcdef1234567890\nPlease fix it."

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class ShareScreensTest {
    @get:Rule
    val rule = createComposeRule()

    private var h = ShareHarness(RawShare(type = "text", text = LONG_TEXT))

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun show(onOpen: (ShareOpen) -> Unit = {}, content: @Composable (ShareViewModel) -> Unit = { ShareScreen(it, onBack = {}, onOpen = onOpen) }) {
        val vm = h.vm()
        rule.setContent { OrreryTheme(darkTheme = false) { content(vm) } }
        h.settle(rule)
    }

    @Test
    fun insertStaysDisabledUntilAPaneIsChosen() {
        show()
        rule.onNodeWithTag("share-preview").assertIsDisplayed()
        rule.onNodeWithTag("share-insert").assertIsNotEnabled()
        rule.onNodeWithTag("share-machine-m1").performClick()
        h.settle(rule)
        rule.onNodeWithTag("share-pane-p1").assertIsDisplayed()
        rule.onNodeWithTag("share-insert").assertIsNotEnabled()
        rule.onNodeWithTag("share-pane-p1").performClick()
        h.settle(rule)
        rule.onNodeWithTag("share-insert").assertIsEnabled()
    }

    @Test
    fun offlineMachineCannotBePicked() {
        show()
        rule.onNodeWithTag("share-machine-m2").assertIsNotEnabled()
        rule.onNodeWithTag("share-machine-m2").performClick()
        h.settle(rule)
        rule.onAllNodesWithTag("share-pane-p1").assertCountEquals(0)
        assertEquals(emptyList<String>(), h.source.focused)
    }

    @Test
    fun secretSwitchControlsWhatIsInserted() {
        var opened: ShareOpen? = null
        show(onOpen = { opened = it })
        rule.onNodeWithTag("share-drop-secrets").assertIsDisplayed()
        rule.onNodeWithTag("share-machine-m1").performClick()
        h.settle(rule)
        rule.onNodeWithTag("share-pane-p2").performClick()
        h.settle(rule)
        rule.onNodeWithTag("share-insert").performClick()
        h.settle(rule)
        assertEquals(ShareOpen("m1", "p2"), opened)
        assertEquals(true, h.drafts.peek("m1", "p2")!!.contains("[removed]"))
    }

    @Test
    fun machineWithNoAgentPaneShowsTheHint() {
        h = ShareHarness(RawShare(type = "text", text = "hi"), listOf(shareMachine("m1", view = agentView())))
        show()
        rule.onNodeWithTag("share-machine-m1").performClick()
        h.settle(rule)
        rule.onNodeWithTag("share-no-pane").assertIsDisplayed()
    }

    @Test
    fun issueReplacesTheWholeBody() {
        h = ShareHarness(RawShare(error = "unsupported"))
        show()
        rule.onNodeWithTag("share-issue").assertIsDisplayed()
        rule.onAllNodesWithTag("share-insert").assertCountEquals(0)
        assertNotNull(h.source)
    }
}

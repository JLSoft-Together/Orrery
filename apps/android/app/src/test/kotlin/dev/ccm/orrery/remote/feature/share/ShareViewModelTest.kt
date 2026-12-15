package dev.ccm.orrery.remote.feature.share

import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.share.api.ShareInbox
import dev.ccm.orrery.remote.feature.share.domain.RawShare
import dev.ccm.orrery.remote.feature.share.domain.ShareIssue
import dev.ccm.orrery.remote.feature.share.domain.classifyShare
import dev.ccm.orrery.remote.feature.share.ui.ShareOpen
import dev.ccm.orrery.remote.feature.share.ui.ShareViewModel
import dev.ccm.orrery.remote.remote.link.LinkStatus
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ShareViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Rig(
        val vm: ShareViewModel,
        val source: FakeShareSource,
        val upload: FakeUpload,
        val drafts: ChatDrafts,
        val inbox: ShareInbox,
        val toasts: MutableList<UiText>,
        val opens: MutableList<ShareOpen>,
        val token: Long,
    )

    private val png = byteArrayOf(0x89.toByte(), 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0)

    private fun TestScope.rig(raw: RawShare, machines: List<dev.ccm.orrery.remote.feature.share.data.ShareMachine> = listOf(shareMachine("m1"))): Rig {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val source = FakeShareSource(machines)
        val upload = FakeUpload()
        val drafts = ChatDrafts()
        val inbox = ShareInbox()
        inbox.offer(classifyShare(raw))
        val token = inbox.pending.value!!.token
        val vm = ShareViewModel(token, inbox, source, upload, drafts)
        val toasts = mutableListOf<UiText>()
        val opens = mutableListOf<ShareOpen>()
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.toasts.collect { toasts += it.text } }
        backgroundScope.launch(StandardTestDispatcher(testScheduler)) { vm.opens.collect { opens += it } }
        runCurrent()
        return Rig(vm, source, upload, drafts, inbox, toasts, opens, token)
    }

    @Test
    fun openingConnectsEveryMachineOnceAndListsThem() = runTest {
        val r = rig(RawShare(type = "text", text = "hi"), listOf(shareMachine("m1"), shareMachine("m2", LinkStatus.Offline)))
        assertEquals(setOf("m1", "m2"), r.source.connected)
        assertEquals(2, r.vm.ui.value.machines.size)
        assertEquals("hi", r.vm.ui.value.plan!!.text)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun parseFailureShowsTheIssueAndNoContent() = runTest {
        val r = rig(RawShare(error = "tooLarge"))
        assertEquals(ShareIssue.TooLarge, r.vm.ui.value.issue)
        assertNull(r.vm.ui.value.content)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun pickingAMachineFocusesItAndClearsThePane() = runTest {
        val r = rig(RawShare(type = "text", text = "hi"))
        r.vm.pickMachine("m1")
        r.vm.pickPane("p1")
        assertEquals("p1", r.vm.ui.value.paneKey)
        r.vm.pickMachine("m1")
        assertNull(r.vm.ui.value.paneKey)
        assertEquals(listOf("m1", "m1"), r.source.focused)
        assertEquals(listOf("p1", "p2"), r.vm.ui.value.panes.map { it.key })
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun machineWithoutChatOffersNoPanes() = runTest {
        val r = rig(RawShare(type = "text", text = "hi"), listOf(shareMachine("m1", view = agentView("p1", chat = false))))
        r.vm.pickMachine("m1")
        assertTrue(r.vm.ui.value.panes.isEmpty())
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun insertTextFillsTheDraftOnlyAndOpensTheChat() = runTest {
        val r = rig(RawShare(type = "text", text = "secret token: abcdef123456 end"))
        r.vm.pickMachine("m1")
        r.vm.pickPane("p2")
        r.vm.insert()
        runCurrent()
        assertEquals("secret token: [removed] end", r.drafts.peek("m1", "p2"))
        assertEquals(listOf(ShareOpen("m1", "p2")), r.opens)
        assertTrue(UiText.Res(R.string.share_inserted) in r.toasts)
        assertFalse(r.vm.ui.value.busy)
        assertTrue(r.upload.calls.isEmpty())
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun turningMaskingOffInsertsTheOriginal() = runTest {
        val r = rig(RawShare(type = "text", text = "token: abcdef123456"))
        r.vm.setDropSecrets(false)
        r.vm.pickMachine("m1")
        r.vm.pickPane("p1")
        r.vm.insert()
        runCurrent()
        assertEquals("token: abcdef123456", r.drafts.peek("m1", "p1"))
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun insertWithoutAPaneDoesNothing() = runTest {
        val r = rig(RawShare(type = "text", text = "hi"))
        r.vm.pickMachine("m1")
        r.vm.insert()
        runCurrent()
        assertTrue(r.opens.isEmpty())
        assertNull(r.drafts.peek("m1", "p1"))
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun imageUploadsToTheTabProjectAndInsertsTheQuotedPath() = runTest {
        val r = rig(RawShare(type = "image", bytes = png, name = "a.png"))
        r.vm.pickMachine("m1")
        r.vm.pickPane("p1")
        r.vm.insert()
        runCurrent()
        assertEquals(listOf(Triple("m1", "C:\\work\\alpha", png.size)), r.upload.calls)
        assertEquals("\"up/a b.png\"", r.drafts.peek("m1", "p1"))
        assertEquals(1, r.opens.size)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun imageWithoutUploadSupportOrRootToastsAndKeepsTheDraftEmpty() = runTest {
        val r = rig(RawShare(type = "image", bytes = png))
        r.upload.supported = false
        r.vm.pickMachine("m1")
        r.vm.pickPane("p1")
        r.vm.insert()
        runCurrent()
        assertTrue(UiText.Res(R.string.share_no_upload) in r.toasts)
        assertNull(r.drafts.peek("m1", "p1"))
        assertTrue(r.opens.isEmpty())
        assertTrue(r.upload.calls.isEmpty())
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun imageWithoutAnyRootCannotUpload() = runTest {
        val r = rig(RawShare(type = "image", bytes = png), listOf(shareMachine("m1", view = agentView("p1", project = null))))
        r.vm.pickMachine("m1")
        r.vm.pickPane("p1")
        r.vm.insert()
        runCurrent()
        assertTrue(UiText.Res(R.string.share_no_upload) in r.toasts)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun uploadFailureToastsTheReasonAndInsertsNothing() = runTest {
        val r = rig(RawShare(type = "image", bytes = png))
        r.upload.outcome = failedUpload
        r.vm.pickMachine("m1")
        r.vm.pickPane("p1")
        r.vm.insert()
        runCurrent()
        assertTrue(UiText.Plain("nope") in r.toasts)
        assertNull(r.drafts.peek("m1", "p1"))
        assertTrue(r.opens.isEmpty())
        assertFalse(r.vm.ui.value.busy)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun leavingWithoutInsertRestoresTheLiveSetAndReleasesTheContent() = runTest {
        val r = rig(RawShare(type = "text", text = "hi"))
        r.vm.onCleared()
        assertEquals(setOf("home"), r.source.restored)
        assertNull(r.inbox.parseOf(r.token))
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun leavingAfterInsertKeepsTheChosenMachineLive() = runTest {
        val r = rig(RawShare(type = "text", text = "hi"))
        r.vm.pickMachine("m1")
        r.vm.pickPane("p1")
        r.vm.insert()
        runCurrent()
        r.vm.onCleared()
        assertNull(r.source.restored)
        r.vm.viewModelScope.cancel()
    }

    @Test
    fun inboxHoldsOneRoutePerShareUntilConsumed() {
        val inbox = ShareInbox()
        inbox.offer(classifyShare(RawShare(type = "text", text = "a")))
        val first = inbox.pending.value!!
        inbox.consume(first)
        assertNull(inbox.pending.value)
        inbox.offer(classifyShare(RawShare(type = "text", text = "b")))
        assertTrue(inbox.pending.value!!.token != first.token)
        assertTrue(inbox.parseOf(first.token) != null)
    }
}

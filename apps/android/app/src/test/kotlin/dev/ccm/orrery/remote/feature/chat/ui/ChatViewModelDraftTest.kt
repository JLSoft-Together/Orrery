package dev.ccm.orrery.remote.feature.chat.ui

import dev.ccm.orrery.remote.feature.chat.data.ChatLogCache
import dev.ccm.orrery.remote.feature.chat.data.FakeChatSource
import dev.ccm.orrery.remote.feature.chat.domain.page
import dev.ccm.orrery.remote.feature.chat.domain.paneJson
import dev.ccm.orrery.remote.feature.chat.domain.tabJson
import dev.ccm.orrery.remote.feature.chat.domain.workspaceJson
import dev.ccm.orrery.remote.feature.drafts.api.DraftsEntry
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Test

class RecordingDrafts(var stored: String? = null) : DraftsEntry {
    val log = mutableListOf<String>()

    override suspend fun restore(machineId: String, paneKey: String): String? = stored

    override fun update(machineId: String, paneKey: String, text: String) {
        log += "update:$machineId:$paneKey:$text"
    }

    override fun flush(machineId: String, paneKey: String) {
        log += "flush"
    }

    override fun hold(machineId: String, paneKey: String) {
        log += "hold"
    }

    override fun delivered(machineId: String, paneKey: String) {
        log += "delivered"
    }

    override fun failed(machineId: String, paneKey: String) {
        log += "failed"
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class ChatViewModelDraftTest {
    private val source = FakeChatSource()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun TestScope.vm(drafts: RecordingDrafts, sendOk: Boolean): ChatViewModel {
        val hello = buildJsonObject { put("role", "full"); put("chat", 1) }
        val pane = paneJson("a", title = "Refactor auth", rail = "idle", menu = null)
        source.feed.value = feedOf(chatViewOf(workspace = workspaceJson(listOf(tabJson("t1", listOf(pane), project = "/w/alpha"))), hello = hello))
        source.commandsFake.responder = { type, _ ->
            when (type) {
                "chat.watch" -> CommandResult.Ok(page(emptyList(), paneKey = "a"))
                "ws.send" -> if (sendOk) CommandResult.Ok(buildJsonObject { }) else CommandResult.Failed(CommandError("offline", null, null))
                else -> CommandResult.Ok(buildJsonObject { })
            }
        }
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        val vm = ChatViewModel("m", "a", source, ChatLogCache(), backgroundScope, { "x" }, dispatcher, drafts = drafts)
        vm.ui.launchIn(backgroundScope)
        runCurrent()
        return vm
    }

    @Test
    fun restoreChangeAndFlushGoThroughTheDraftStore() = runTest {
        val drafts = RecordingDrafts(stored = "left over")
        val vm = vm(drafts, sendOk = true)
        assertEquals("left over", vm.restoredDraft())
        vm.draftChanged("abc")
        vm.flushDraft()
        assertEquals(listOf("update:m:a:abc", "flush"), drafts.log)
    }

    @Test
    fun aDeliveredMessageHoldsThenClearsTheDraft() = runTest {
        val drafts = RecordingDrafts()
        val vm = vm(drafts, sendOk = true)
        var accepted = false
        vm.submit("hello") { accepted = true }
        runCurrent()
        assertEquals(true, accepted)
        assertEquals(listOf("hold", "delivered"), drafts.log)
    }

    @Test
    fun anUndeliveredMessageKeepsTheDraft() = runTest {
        val drafts = RecordingDrafts()
        val vm = vm(drafts, sendOk = false)
        vm.submit("hello")
        runCurrent()
        assertEquals(listOf("hold", "failed"), drafts.log)
    }

    @Test
    fun withoutAStoreNothingBreaks() = runTest {
        val vm = vm(RecordingDrafts(), sendOk = true)
        assertEquals(null, ChatViewModel("m", "a", source, ChatLogCache(), backgroundScope, { "x" }).restoredDraft())
        vm.draftChanged("x")
    }
}

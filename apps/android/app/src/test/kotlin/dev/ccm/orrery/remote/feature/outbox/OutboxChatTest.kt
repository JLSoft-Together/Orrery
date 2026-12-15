package dev.ccm.orrery.remote.feature.outbox

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.chat.data.ChatLogCache
import dev.ccm.orrery.remote.feature.chat.data.FakeChatSource
import dev.ccm.orrery.remote.feature.chat.domain.OutboxState
import dev.ccm.orrery.remote.feature.chat.domain.page
import dev.ccm.orrery.remote.feature.chat.domain.paneJson
import dev.ccm.orrery.remote.feature.chat.domain.tabJson
import dev.ccm.orrery.remote.feature.chat.domain.workspaceJson
import dev.ccm.orrery.remote.feature.chat.ui.ChatViewModel
import dev.ccm.orrery.remote.feature.chat.ui.chatViewOf
import dev.ccm.orrery.remote.feature.chat.ui.feedOf
import dev.ccm.orrery.remote.feature.outbox.api.Enqueued
import dev.ccm.orrery.remote.feature.outbox.api.OutboxEntryPoint
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.link.LinkState
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class FakeQueue(var result: Enqueued = Enqueued.Queued) : OutboxEntryPoint {
    val queued = mutableListOf<String>()

    override suspend fun enqueue(machineId: String, paneKey: String, text: String): Enqueued {
        if (result == Enqueued.Queued) queued += text
        return result
    }

    @Composable
    override fun Pending(machineId: String, paneKey: String, onEdit: (String) -> Unit, modifier: Modifier) = Unit
}

@OptIn(ExperimentalCoroutinesApi::class)
class OutboxChatTest {
    private val source = FakeChatSource()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun sends() = source.commandsFake.calls.filter { it.first == "ws.send" }

    private fun setup(online: Boolean, rules: List<String> = emptyList()) {
        val hello = buildJsonObject {
            put("role", "full")
            put("chat", 1)
            put("dangerRules", JsonArray(rules.map { JsonPrimitive(it) }))
        }
        val pane = paneJson("a", title = "Refactor auth", rail = "idle")
        val feed = feedOf(chatViewOf(workspace = workspaceJson(listOf(tabJson("t1", listOf(pane), project = "/w/alpha"))), hello = hello))
        source.feed.value = if (online) feed else feed.copy(link = LinkState())
        source.commandsFake.responder = { type, _ ->
            if (type == "chat.watch") CommandResult.Ok(page(emptyList(), paneKey = "a")) else CommandResult.Ok(buildJsonObject { })
        }
    }

    private class Probe(val vm: ChatViewModel, val queue: FakeQueue) {
        val toasts = mutableListOf<UiText>()
    }

    private fun TestScope.probe(queue: FakeQueue = FakeQueue()): Probe {
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        val vm = ChatViewModel("m", "a", source, ChatLogCache(), backgroundScope, { "x" }, dispatcher, queue = queue)
        val probe = Probe(vm, queue)
        vm.ui.launchIn(backgroundScope)
        vm.runner.toasts.onEach { probe.toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        return probe
    }

    @Test
    fun offlineSubmitGoesToTheOutboxNotTheWire() = runTest {
        setup(online = false)
        val p = probe()
        var accepted = false
        p.vm.submit("  run tests ") { accepted = true }
        runCurrent()
        assertTrue(accepted)
        assertEquals(listOf("run tests"), p.queue.queued)
        assertTrue(sends().isEmpty())
        assertTrue(p.vm.outbox.value.isEmpty())
        assertEquals(listOf<UiText>(UiText.Res(R.string.outbox_queued)), p.toasts)
    }

    @Test
    fun onlineSubmitStillSendsDirectly() = runTest {
        setup(online = true)
        val p = probe()
        p.vm.submit("hello") {}
        runCurrent()
        assertEquals(1, sends().size)
        assertTrue(p.queue.queued.isEmpty())
    }

    @Test
    fun dangerousTextIsNeverQueuedBehindTheOwnersBack() = runTest {
        setup(online = false, rules = listOf("rm -rf"))
        val p = probe()
        p.vm.submit("rm -rf build") {}
        runCurrent()
        p.vm.danger.prompt.answer(true)
        runCurrent()
        assertTrue(p.queue.queued.isEmpty())
    }

    @Test
    fun aFullQueueFallsBackToTheUnsentBubbleWithAToast() = runTest {
        setup(online = false)
        source.commandsFake.failWith("offline")
        val p = probe(FakeQueue(Enqueued.Full))
        p.vm.submit("hello") {}
        runCurrent()
        assertTrue(UiText.Res(R.string.outbox_full) in p.toasts)
        assertEquals(OutboxState.Unsent, p.vm.outbox.value.single().state)
    }

    @Test
    fun anOfflineErrorAfterTheLinkDroppedMidSendMovesTheBubbleToTheOutbox() = runTest {
        setup(online = true)
        val p = probe()
        source.commandsFake.failWith("offline")
        p.vm.submit("hello") {}
        runCurrent()
        assertEquals(listOf("hello"), p.queue.queued)
        assertTrue(p.vm.outbox.value.isEmpty())
    }

    @Test
    fun otherErrorsKeepTheOldUnsentBehaviour() = runTest {
        setup(online = true)
        val p = probe()
        source.commandsFake.failWith("timeout")
        p.vm.submit("hello") {}
        runCurrent()
        assertTrue(p.queue.queued.isEmpty())
        assertEquals(OutboxState.Unsent, p.vm.outbox.value.single().state)
    }
}

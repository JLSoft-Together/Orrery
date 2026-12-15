package dev.ccm.orrery.remote.feature.chat.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.chat.data.FakeChatSource
import dev.ccm.orrery.remote.feature.chat.domain.OpenTarget
import dev.ccm.orrery.remote.feature.chat.domain.paneJson
import dev.ccm.orrery.remote.feature.chat.domain.tabJson
import dev.ccm.orrery.remote.feature.chat.domain.workspaceJson
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.link.LinkState
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ChatHomeViewModelTest {
    private val source = FakeChatSource()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Probe(val vm: ChatHomeViewModel) {
        var ui = ChatHomeUi()
        val toasts = mutableListOf<UiText>()
        val opens = mutableListOf<OpenTarget>()
        fun content(): ChatHomeContent = (ui.body as UiState.Content).value
    }

    private fun TestScope.probe(): Probe {
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        val vm = ChatHomeViewModel("m", source, { "text" }, work = dispatcher)
        val probe = Probe(vm)
        vm.ui.onEach { probe.ui = it }.launchIn(backgroundScope)
        vm.runner.toasts.onEach { probe.toasts += it.text }.launchIn(backgroundScope)
        vm.opens.onEach { probe.opens += it }.launchIn(backgroundScope)
        runCurrent()
        return probe
    }

    @Test
    fun groupsWaitingFirstThenRecentByTime() = runTest {
        source.feed.value = feedOf()
        val p = probe()
        val c = p.content()
        assertEquals(listOf("b"), c.waiting.map { it.key })
        assertEquals(listOf("a", "c", "d", "e"), c.rest.map { it.key })
        assertEquals("/w/alpha", c.recentDir)
        assertEquals(listOf("alpha", "beta"), c.choices.map { it.label })
        assertFalse(c.searchable)
        assertTrue(p.ui.chatEnabled)
        assertTrue(p.ui.online)
    }

    @Test
    fun searchFiltersByTitleProjectAndLastText() = runTest {
        source.feed.value = feedOf()
        val p = probe()
        p.vm.setQuery("readme")
        runCurrent()
        assertEquals(listOf("c"), p.content().rest.map { it.key })
        assertTrue(p.content().waiting.isEmpty())
        assertTrue(p.content().searchable)
        p.vm.setQuery("beta")
        runCurrent()
        assertEquals(listOf("e"), p.content().rest.map { it.key })
    }

    @Test
    fun loadingUntilWorkspaceThenErrorAfterTimeoutWhenOffline() = runTest {
        source.feed.value = feedOf(chatViewOf(workspace = null), link = LinkState())
        val p = probe()
        assertTrue(p.ui.body is UiState.Loading)
        advanceTimeBy(10_100)
        runCurrent()
        assertTrue(p.ui.body is UiState.Error)
        p.vm.retry()
        runCurrent()
        assertTrue(p.ui.body is UiState.Loading)
        assertEquals(1, source.retries)
        source.feed.value = feedOf()
        runCurrent()
        assertTrue(p.ui.body is UiState.Content)
    }

    @Test
    fun emptyWorkspaceIsContentWithNoRows() = runTest {
        source.feed.value = feedOf(chatViewOf(workspace = workspaceJson(emptyList())))
        val p = probe()
        assertTrue(p.content().waiting.isEmpty() && p.content().rest.isEmpty())
    }

    @Test
    fun newSessionOpensOnceThePaneAppears() = runTest {
        source.feed.value = feedOf()
        source.commandsFake.responder = { type, _ ->
            CommandResult.Ok(if (type == "ws.open") buildJsonObject { put("paneKey", "n") } else buildJsonObject { })
        }
        val p = probe()
        p.vm.openNew("claude", "/w/alpha")
        runCurrent()
        assertTrue(p.opens.isEmpty())
        val fields = source.commandsFake.calls.single { it.first == "ws.open" }.second!!
        assertEquals("\"/w/alpha\"", fields["cwd"].toString())
        assertEquals("\"claude\"", fields["preset"].toString())
        source.feed.value = feedOf(
            chatViewOf(
                workspace = workspaceJson(listOf(tabJson("t1", listOf(paneJson("n", title = "new")), project = "/w/alpha"))),
            ),
        )
        runCurrent()
        assertEquals(listOf(OpenTarget("n", "s-n", true)), p.opens)
    }

    @Test
    fun newSessionToastsWhenThePaneNeverAppears() = runTest {
        source.feed.value = feedOf()
        source.commandsFake.responder = { _, _ -> CommandResult.Ok(buildJsonObject { put("paneKey", "ghost") }) }
        val p = probe()
        p.vm.openNew("shell", "/w/alpha")
        advanceTimeBy(8_100)
        runCurrent()
        assertTrue(p.opens.isEmpty())
        assertEquals(UiText.Res(R.string.pane_opened), p.toasts.last())
    }

    @Test
    fun newSessionNeedsFullRole() = runTest {
        source.feed.value = feedOf(chatViewOf(hello = helloOf(role = "chat")))
        val p = probe()
        p.vm.openNew("claude", "/w/alpha")
        runCurrent()
        assertTrue(source.commandsFake.calls.none { it.first == "ws.open" })
        assertEquals(UiText.Res(R.string.role_need_full), p.toasts.last())
    }

    @Test
    fun rowTargetIsChatOnlyForAgentsOnChatMachines() = runTest {
        source.feed.value = feedOf()
        val p = probe()
        val rows = p.content().rest.associateBy { it.key }
        assertTrue(p.vm.targetOf(rows.getValue("a")).chat)
        assertFalse(p.vm.targetOf(rows.getValue("d")).chat)
        source.feed.value = feedOf(chatViewOf(hello = helloOf(chat = false)))
        runCurrent()
        assertFalse(p.vm.targetOf(p.content().rest.first { it.key == "a" }).chat)
    }
}

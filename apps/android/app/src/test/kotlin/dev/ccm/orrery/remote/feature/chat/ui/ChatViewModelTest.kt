package dev.ccm.orrery.remote.feature.chat.ui

import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.chat.data.ChatLogCache
import dev.ccm.orrery.remote.feature.chat.data.FakeChatSource
import dev.ccm.orrery.remote.feature.chat.domain.ChatLog
import dev.ccm.orrery.remote.feature.chat.domain.ai
import dev.ccm.orrery.remote.feature.chat.domain.itemsEvent
import dev.ccm.orrery.remote.feature.chat.domain.me
import dev.ccm.orrery.remote.feature.chat.domain.page
import dev.ccm.orrery.remote.feature.chat.domain.pageOf
import dev.ccm.orrery.remote.remote.command.CommandResult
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
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ChatViewModelTest {
    private val source = FakeChatSource()
    private val cache = ChatLogCache()

    @After
    fun tearDown() = Dispatchers.resetMain()

    init {
        source.feed.value = feedOf()
        source.commandsFake.responder = { type, _ ->
            when (type) {
                "chat.watch" -> CommandResult.Ok(page(chatItems(), paneKey = "a", older = 5))
                else -> CommandResult.Ok(buildJsonObject { })
            }
        }
    }

    private class Probe(val vm: ChatViewModel) {
        var ui = ChatUi()
        val toasts = mutableListOf<UiText>()
        fun content(): ChatContent = (ui.body as UiState.Content).value
    }

    private fun TestScope.probe(paneKey: String = "a"): Probe {
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        val vm = ChatViewModel("m", paneKey, source, cache, backgroundScope, { (it as? UiText.Res)?.let { r -> "res${r.id}" }.orEmpty() }, dispatcher)
        val probe = Probe(vm)
        vm.ui.onEach { probe.ui = it }.launchIn(backgroundScope)
        vm.runner.toasts.onEach { probe.toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        return probe
    }

    @Test
    fun loadsEntriesWithParsedMarkdownAndStableKeys() = runTest {
        val p = probe()
        val c = p.content()
        assertEquals("Refactor auth", c.pane.title)
        assertEquals("alpha", c.project)
        assertEquals("Claude", c.agentName)
        assertEquals(64, c.contextPct)
        assertTrue(c.hasOlder)
        assertEquals(listOf("chat-m1", "chat-t1", "chat-a1", "chat-f1", "chat-m2", "chat-s1", "chat-a2"), c.entries.map { it.key })
        val ai = c.entries.filterIsInstance<ChatEntry.Ai>().first()
        assertTrue(ai.blocks.size >= 6)
    }

    @Test
    fun unchangedEntriesKeepTheirInstanceWhenOneItemChanges() = runTest {
        val p = probe()
        val before = p.content().entries
        source.bus.tryEmit(itemsEvent(listOf(ai("a2", 60, "All tests pass, really.", rev = 2)), paneKey = "a"))
        runCurrent()
        val after = p.content().entries
        assertEquals(before.size, after.size)
        before.indices.forEach { i ->
            if (before[i].key == "chat-a2") assertTrue(before[i] !== after[i]) else assertSame(before[i], after[i])
        }
    }

    @Test
    fun cachedLogPaintsAtOnceWithoutWaitingForWatch() = runTest {
        source.commandsFake.responder = { _, _ -> CommandResult.Failed(dev.ccm.orrery.remote.remote.command.CommandError("offline", null, null)) }
        cache.keep("m|a", ChatLog("a").addPage(pageOf(page(listOf(me("m1", 1, "cached")), paneKey = "a"))))
        val p = probe()
        assertEquals(listOf("chat-m1"), p.content().entries.map { it.key })
    }

    @Test
    fun missingPaneIsGoneNotLoading() = runTest {
        val p = probe("zzz")
        assertTrue(p.ui.body is UiState.Empty)
    }

    @Test
    fun workspaceNotLoadedYetIsLoading() = runTest {
        source.feed.value = feedOf(chatViewOf(workspace = null))
        val p = probe()
        assertTrue(p.ui.body is UiState.Loading)
    }

    @Test
    fun watchFailureWithNothingShownIsErrorAndRetryRecovers() = runTest {
        source.commandsFake.failWith("offline")
        val p = probe()
        assertTrue(p.ui.body is UiState.Error)
        source.commandsFake.responder = { _, _ -> CommandResult.Ok(page(chatItems(), paneKey = "a")) }
        p.vm.retry()
        runCurrent()
        assertEquals(1, source.retries)
        assertNotNull(p.content())
    }

    @Test
    fun deniedWatchSetsUnsupportedAndKeepsPane() = runTest {
        source.commandsFake.failWith("denied")
        val p = probe()
        assertTrue(p.ui.unsupported)
        assertEquals("a", p.ui.pane?.key)
    }

    @Test
    fun onlinePaneStateAndRoleFollowTheFeed() = runTest {
        source.feed.value = feedOf(chatViewOf(hello = helloOf(role = "view")))
        val p = probe()
        assertTrue(p.ui.online)
        assertTrue(!p.ui.role.canChat)
    }

    @Test
    fun pauseUnwatchesAndLoadOlderRequestsPage() = runTest {
        val p = probe()
        p.vm.loadOlder()
        runCurrent()
        assertTrue(source.commandsFake.types().contains("chat.page"))
        p.vm.pause()
        runCurrent()
        assertEquals("chat.unwatch", source.commandsFake.types().last())
    }
}

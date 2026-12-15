package dev.ccm.orrery.remote.feature.chat.data

import dev.ccm.orrery.remote.feature.chat.domain.ChatAi
import dev.ccm.orrery.remote.feature.chat.domain.ai
import dev.ccm.orrery.remote.feature.chat.domain.itemsEvent
import dev.ccm.orrery.remote.feature.chat.domain.me
import dev.ccm.orrery.remote.feature.chat.domain.page
import dev.ccm.orrery.remote.feature.chat.domain.resetEvent
import dev.ccm.orrery.remote.remote.command.CommandResult
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ChatWatcherTest {
    private val source = FakeChatSource()
    private var watchReply: JsonObject = page(listOf(me("u1", 10, "hi"), ai("a1", 20, "hello")), older = 5)

    init {
        source.commandsFake.responder = { type, _ ->
            when (type) {
                "chat.watch" -> CommandResult.Ok(watchReply)
                "chat.page" -> CommandResult.Ok(page(listOf(me("u0", 1, "old")), older = null))
                else -> CommandResult.Ok(buildJsonObject { })
            }
        }
    }

    private fun TestScope.watcher(cache: ChatLogCache? = null, key: String? = null): ChatWatcher {
        val scope: CoroutineScope = backgroundScope
        return ChatWatcher("a", source.commandsFake, source.bus, scope, scope, cache, key).also { it.start() }
    }

    @Test
    fun watchLoadsNewestPageEventsUpsertByRevAndLoadOlderPrepends() = runTest {
        val w = watcher()
        runCurrent()
        assertFalse(w.state.value.loading)
        assertEquals(listOf("u1", "a1"), w.state.value.log.view.map { it.id })
        source.bus.tryEmit(itemsEvent(listOf(ai("a1", 20, "hello there", rev = 2), ai("a2", 30, "more"))))
        runCurrent()
        val items = w.state.value.log.view
        assertEquals("hello there", (items[1] as ChatAi).text)
        assertEquals(3, items.size)
        w.loadOlder()
        assertEquals("u0", w.state.value.log.view.first().id)
        assertFalse(w.state.value.log.hasOlder)
        assertFalse(w.state.value.loadingOlder)
        w.close()
        runCurrent()
        assertEquals("chat.unwatch", source.commandsFake.types().last())
    }

    @Test
    fun loadOlderSendsGenBeforeAndLimit() = runTest {
        val w = watcher()
        runCurrent()
        w.loadOlder()
        val fields = source.commandsFake.calls.last { it.first == "chat.page" }.second!!
        assertEquals("\"g1\"", fields["gen"].toString())
        assertEquals("5", fields["before"].toString())
        assertEquals("30", fields["limit"].toString())
        w.loadOlder()
        assertEquals(1, source.commandsFake.types().count { it == "chat.page" })
    }

    @Test
    fun resetAndNewHelloWatchAgain() = runTest {
        watcher()
        runCurrent()
        source.bus.tryEmit(resetEvent("a", "g2"))
        runCurrent()
        source.bus.tryEmit(buildJsonObject { put("t", "hello") })
        runCurrent()
        assertEquals(3, source.commandsFake.types().count { it == "chat.watch" })
    }

    @Test
    fun deniedMeansOldDesktop() = runTest {
        source.commandsFake.failWith("denied")
        val w = watcher()
        runCurrent()
        assertTrue(w.state.value.unsupported)
        assertFalse(w.state.value.loading)
    }

    @Test
    fun otherFailureKeepsErrorCodeUntilNextSuccess() = runTest {
        source.commandsFake.failWith("offline")
        val w = watcher()
        runCurrent()
        assertEquals("offline", w.state.value.error)
        assertFalse(w.state.value.unsupported)
        source.commandsFake.responder = { _, _ -> CommandResult.Ok(watchReply) }
        w.watch()
        assertNull(w.state.value.error)
        assertEquals(2, w.state.value.log.view.size)
    }

    @Test
    fun pauseUnwatchesAndIgnoresEventsResumeWatchesAgain() = runTest {
        val w = watcher()
        runCurrent()
        w.pause()
        runCurrent()
        assertEquals("chat.unwatch", source.commandsFake.types().last())
        source.bus.tryEmit(itemsEvent(listOf(ai("a9", 90, "x"))))
        runCurrent()
        assertEquals(2, w.state.value.log.view.size)
        w.resume()
        runCurrent()
        assertEquals("chat.watch", source.commandsFake.types().last())
    }

    @Test
    fun otherPaneEventsAreIgnored() = runTest {
        val w = watcher()
        runCurrent()
        source.bus.tryEmit(itemsEvent(listOf(ai("z", 99, "x")), paneKey = "b"))
        runCurrent()
        assertEquals(2, w.state.value.log.view.size)
    }

    @Test
    fun reopenedChatStartsFromTheCachedPage() = runTest {
        val cache = ChatLogCache()
        val first = watcher(cache, "m1|a")
        runCurrent()
        first.close()
        runCurrent()
        val again = ChatWatcher("a", source.commandsFake, source.bus, backgroundScope, backgroundScope, cache, "m1|a")
        assertFalse(again.state.value.loading)
        assertEquals(2, again.state.value.log.view.size)
    }

    @Test
    fun cacheKeepsOnlyTheLatestEightLogs() {
        val cache = ChatLogCache(max = 2)
        val loaded = dev.ccm.orrery.remote.feature.chat.domain.ChatLog("p").addPage(
            dev.ccm.orrery.remote.feature.chat.domain.pageOf(page(listOf(me("m", 1)), paneKey = "p")),
        )
        cache.keep("k1", loaded)
        cache.keep("k2", loaded)
        cache.keep("k3", loaded)
        assertFalse(cache.take("k1", "p").loaded)
        assertTrue(cache.take("k3", "p").loaded)
        cache.keep("empty", dev.ccm.orrery.remote.feature.chat.domain.ChatLog("p"))
        assertFalse(cache.take("empty", "p").loaded)
    }
}

package dev.ccm.orrery.remote.feature.outbox

import dev.ccm.orrery.remote.feature.outbox.domain.OUTBOX_TTL_MILLIS
import dev.ccm.orrery.remote.feature.outbox.domain.StoredState
import dev.ccm.orrery.remote.feature.outbox.engine.OutboxFlusher
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class OutboxFlusherTest {
    private fun TestScope.setup(ready: Boolean = false): Triple<MemoryOutboxStore, FakeOutboxSource, OutboxFlusher> {
        val store = MemoryOutboxStore()
        val source = FakeOutboxSource(ready)
        val flusher = OutboxFlusher(store, source, backgroundScope) { testScheduler.currentTime }
        flusher.start()
        return Triple(store, source, flusher)
    }

    @Test
    fun airplaneTenMinutesThenReconnectSendsInOrderAndEmptiesTheOutbox() = runTest {
        val (store, source, _) = setup(ready = false)
        store.add("m", "p1", 0, "one", testScheduler.currentTime)
        store.add("m", "p1", 0, "two", testScheduler.currentTime)
        runCurrent()
        advanceTimeBy(10 * 60_000L)
        runCurrent()
        assertTrue(source.commands.sent.isEmpty())
        assertEquals(2, store.rows.value.size)
        source.state.value = source.state.value.copy(ready = true)
        runCurrent()
        assertEquals(listOf("p1" to "one", "p1" to "two"), source.commands.sent)
        assertTrue(store.rows.value.isEmpty())
    }

    @Test
    fun turnChangedWhileOfflineHoldsTheMessageAndBlocksLaterOnesInThatPane() = runTest {
        val (store, source, _) = setup(ready = false)
        store.add("m", "p1", 0, "one", 0)
        store.add("m", "p1", 0, "two", 0)
        source.state.value = source.state.value.copy(workspace = workspace(mapOf("p1" to 1_700_000_000_000L)))
        runCurrent()
        source.state.value = source.state.value.copy(ready = true)
        runCurrent()
        assertTrue(source.commands.sent.isEmpty())
        assertEquals(listOf(StoredState.Held, StoredState.Queued), store.rows.value.map { it.state })
    }

    @Test
    fun otherPanesStillFlushWhenOneIsHeld() = runTest {
        val (store, source, _) = setup(ready = true)
        source.state.value = source.state.value.copy(workspace = workspace(mapOf("p1" to 1_700_000_000_000L, "p2" to 0L)))
        store.add("m", "p1", 0, "held", 0)
        store.add("m", "p2", 0, "fine", 0)
        runCurrent()
        assertEquals(listOf("p2" to "fine"), source.commands.sent)
        assertEquals(listOf("held"), store.rows.value.map { it.text })
    }

    @Test
    fun sendAnywayForcesAHeldMessageOut() = runTest {
        val (store, source, _) = setup(ready = true)
        source.state.value = source.state.value.copy(workspace = workspace(mapOf("p1" to 1_700_000_000_000L)))
        val id = store.add("m", "p1", 0, "held", 0)
        runCurrent()
        assertTrue(source.commands.sent.isEmpty())
        store.setState(id, StoredState.Forced)
        runCurrent()
        assertEquals(listOf("p1" to "held"), source.commands.sent)
        assertTrue(store.rows.value.isEmpty())
    }

    @Test
    fun expiredMessagesAreKeptButNeverSent() = runTest {
        val (store, source, _) = setup(ready = false)
        store.add("m", "p1", 0, "late", testScheduler.currentTime)
        runCurrent()
        advanceTimeBy(OUTBOX_TTL_MILLIS + 1)
        source.state.value = source.state.value.copy(ready = true)
        runCurrent()
        assertTrue(source.commands.sent.isEmpty())
        assertEquals(1, store.rows.value.size)
    }

    @Test
    fun roleLostWhileOfflineKeepsMessagesQueued() = runTest {
        val (store, source, _) = setup(ready = true)
        source.state.value = source.state.value.copy(role = DeviceRole.View)
        store.add("m", "p1", 0, "one", 0)
        runCurrent()
        assertTrue(source.commands.sent.isEmpty())
        source.state.value = source.state.value.copy(role = DeviceRole.Chat)
        runCurrent()
        assertEquals(1, source.commands.sent.size)
    }

    @Test
    fun offlineErrorStopsTheFlushAndKeepsEverything() = runTest {
        val (store, source, _) = setup(ready = true)
        source.commands.failure = "offline"
        store.add("m", "p1", 0, "one", 0)
        store.add("m", "p1", 0, "two", 0)
        runCurrent()
        assertEquals(2, store.rows.value.size)
        assertTrue(store.rows.value.all { it.state == StoredState.Queued })
        source.commands.failure = null
        source.state.value = source.state.value.copy(ready = false)
        runCurrent()
        source.state.value = source.state.value.copy(ready = true)
        runCurrent()
        assertTrue(store.rows.value.isEmpty())
    }

    @Test
    fun otherErrorMarksTheMessageFailedForTheOwnerToDecide() = runTest {
        val (store, source, _) = setup(ready = true)
        source.commands.failure = "denied"
        store.add("m", "p1", 0, "one", 0)
        runCurrent()
        assertEquals(StoredState.Failed, store.rows.value.single().state)
    }

    @Test
    fun staleRowsOlderThanADayArePrunedAtStart() = runTest {
        val store = MemoryOutboxStore()
        advanceTimeBy(2 * 24 * 60 * 60_000L)
        store.add("m", "p1", 0, "ancient", 0)
        store.add("m", "p1", 0, "recent", testScheduler.currentTime)
        OutboxFlusher(store, FakeOutboxSource(false), backgroundScope) { testScheduler.currentTime }.start()
        runCurrent()
        assertEquals(listOf("recent"), store.rows.value.map { it.text })
    }
}

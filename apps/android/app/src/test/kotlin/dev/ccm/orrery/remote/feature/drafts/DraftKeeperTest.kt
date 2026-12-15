package dev.ccm.orrery.remote.feature.drafts

import dev.ccm.orrery.remote.feature.drafts.domain.DRAFT_DEBOUNCE_MILLIS
import dev.ccm.orrery.remote.feature.drafts.domain.DRAFT_MAX_AGE_MILLIS
import dev.ccm.orrery.remote.feature.drafts.domain.DraftKeeper
import dev.ccm.orrery.remote.feature.drafts.domain.DraftStore
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class MemoryDraftStore : DraftStore {
    val rows = HashMap<Pair<String, String>, String>()
    var saves = 0
    var deletes = 0
    var prunedBefore: Long? = null

    override suspend fun load(machineId: String, paneKey: String): String? = rows[machineId to paneKey]

    override suspend fun save(machineId: String, paneKey: String, text: String) {
        saves++
        rows[machineId to paneKey] = text
    }

    override suspend fun delete(machineId: String, paneKey: String) {
        deletes++
        rows.remove(machineId to paneKey)
    }

    override suspend fun prune(beforeMillis: Long) {
        prunedBefore = beforeMillis
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class DraftKeeperTest {
    private fun TestScope.keeper(store: MemoryDraftStore) = DraftKeeper(store, backgroundScope)

    @Test
    fun typingIsSavedOnceAfterTheDebounce() = runTest {
        val store = MemoryDraftStore()
        val keeper = keeper(store)
        keeper.update("m", "p", "h")
        advanceTimeBy(100)
        keeper.update("m", "p", "he")
        advanceTimeBy(100)
        keeper.update("m", "p", "hel")
        advanceTimeBy(DRAFT_DEBOUNCE_MILLIS - 1)
        runCurrent()
        assertEquals(0, store.saves)
        advanceTimeBy(2)
        runCurrent()
        assertEquals(1, store.saves)
        assertEquals("hel", store.rows["m" to "p"])
    }

    @Test
    fun aNewKeeperOverTheSameStoreRestoresAfterAProcessRestart() = runTest {
        val store = MemoryDraftStore()
        keeper(store).update("m", "p", "half written")
        advanceTimeBy(DRAFT_DEBOUNCE_MILLIS + 1)
        runCurrent()
        val reborn = keeper(store)
        assertEquals("half written", reborn.restore("m", "p"))
        assertNull(reborn.restore("m", "other"))
        assertNull(reborn.restore("m2", "p"))
    }

    @Test
    fun clearingTheFieldDeletesTheDraft() = runTest {
        val store = MemoryDraftStore()
        val keeper = keeper(store)
        keeper.update("m", "p", "x")
        advanceTimeBy(DRAFT_DEBOUNCE_MILLIS + 1)
        runCurrent()
        keeper.update("m", "p", "  ")
        advanceTimeBy(DRAFT_DEBOUNCE_MILLIS + 1)
        runCurrent()
        assertNull(store.rows["m" to "p"])
        assertNull(keeper.restore("m", "p"))
    }

    @Test
    fun flushWritesAtOnce() = runTest {
        val store = MemoryDraftStore()
        val keeper = keeper(store)
        keeper.update("m", "p", "quick")
        keeper.flush("m", "p")
        runCurrent()
        assertEquals("quick", store.rows["m" to "p"])
        advanceTimeBy(DRAFT_DEBOUNCE_MILLIS * 2)
        runCurrent()
        assertEquals(1, store.saves)
    }

    @Test
    fun aSubmittedDraftStaysStoredUntilTheDesktopAcks() = runTest {
        val store = MemoryDraftStore()
        val keeper = keeper(store)
        keeper.update("m", "p", "send me")
        keeper.hold("m", "p")
        runCurrent()
        assertEquals("send me", store.rows["m" to "p"])
        keeper.update("m", "p", "")
        advanceTimeBy(DRAFT_DEBOUNCE_MILLIS * 2)
        runCurrent()
        assertEquals("send me", store.rows["m" to "p"])
        keeper.delivered("m", "p")
        runCurrent()
        assertNull(store.rows["m" to "p"])
        assertNull(keeper.restore("m", "p"))
    }

    @Test
    fun aFailedSendKeepsTheDraftAndLetsTheOwnerClearItLater() = runTest {
        val store = MemoryDraftStore()
        val keeper = keeper(store)
        keeper.update("m", "p", "retry me")
        keeper.hold("m", "p")
        keeper.failed("m", "p")
        runCurrent()
        assertEquals("retry me", store.rows["m" to "p"])
        keeper.update("m", "p", "")
        advanceTimeBy(DRAFT_DEBOUNCE_MILLIS + 1)
        runCurrent()
        assertNull(store.rows["m" to "p"])
    }

    @Test
    fun restoringReleasesTheHoldSoALaterClearWorks() = runTest {
        val store = MemoryDraftStore()
        val keeper = keeper(store)
        keeper.update("m", "p", "again")
        keeper.hold("m", "p")
        runCurrent()
        assertEquals("again", keeper.restore("m", "p"))
        keeper.update("m", "p", "")
        advanceTimeBy(DRAFT_DEBOUNCE_MILLIS + 1)
        runCurrent()
        assertNull(store.rows["m" to "p"])
    }

    @Test
    fun draftsOfDifferentPanesStayApart() = runTest {
        val store = MemoryDraftStore()
        val keeper = keeper(store)
        keeper.update("m", "a", "one")
        keeper.update("m", "b", "two")
        advanceTimeBy(DRAFT_DEBOUNCE_MILLIS + 1)
        runCurrent()
        assertEquals("one", keeper.restore("m", "a"))
        assertEquals("two", keeper.restore("m", "b"))
        keeper.delivered("m", "a")
        runCurrent()
        assertNull(store.rows["m" to "a"])
        assertEquals("two", store.rows["m" to "b"])
    }

    @Test
    fun pruneDropsDraftsOlderThanThirtyDays() = runTest {
        val store = MemoryDraftStore()
        keeper(store).prune(nowMillis = 100L * 24 * 3600 * 1000)
        assertEquals(100L * 24 * 3600 * 1000 - DRAFT_MAX_AGE_MILLIS, store.prunedBefore)
    }
}

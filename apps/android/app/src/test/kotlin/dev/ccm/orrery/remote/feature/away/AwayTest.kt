package dev.ccm.orrery.remote.feature.away

import dev.ccm.orrery.remote.feature.away.domain.AWAY_MIN_GAP_MILLIS
import dev.ccm.orrery.remote.feature.away.domain.AwayGroup
import dev.ccm.orrery.remote.feature.away.domain.AwayMark
import dev.ccm.orrery.remote.feature.away.domain.awayDue
import dev.ccm.orrery.remote.feature.away.domain.computeAway
import dev.ccm.orrery.remote.feature.away.domain.markFromSnapshot
import dev.ccm.orrery.remote.feature.away.data.FileAwayStore
import dev.ccm.orrery.remote.feature.away.engine.AwayController
import dev.ccm.orrery.remote.feature.away.engine.AwayFeed
import dev.ccm.orrery.remote.feature.away.engine.AwayTracker
import dev.ccm.orrery.remote.feature.away.engine.MemoryAwayStore
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private fun iso(ms: Long): String = java.time.Instant.ofEpochMilli(ms).toString()

private fun term(id: String, status: String, since: Long? = null) = buildJsonObject {
    put("id", JsonPrimitive(id))
    put("status", JsonPrimitive(status))
    if (since != null) put("statusSince", JsonPrimitive(iso(since)))
}

private fun event(kind: String, at: Long, id: String? = null, from: String? = null, to: String? = null) = buildJsonObject {
    put("kind", JsonPrimitive(kind))
    put("at", JsonPrimitive(iso(at)))
    if (id != null) put("terminalId", JsonPrimitive(id))
    if (from != null || to != null) put("data", buildJsonObject { from?.let { put("from", JsonPrimitive(it)) }; to?.let { put("to", JsonPrimitive(it)) } })
}

private fun snapshot(terminals: List<JsonObject>, activity: List<JsonObject> = emptyList()): JsonObject = buildJsonObject {
    put("terminals", JsonArray(terminals))
    put("activity", JsonArray(activity))
}

class AwaySummaryTest {
    private val left = 1_000_000L

    @Test
    fun markTakesLatestActivityAsRef() {
        val mark = markFromSnapshot(snapshot(listOf(term("a", "working", 5_000)), listOf(event("x", 9_000))), left)
        assertEquals(9_000L, mark.ref)
        assertEquals(mapOf("a" to "working"), mark.statuses)
        assertEquals(left, mark.leftAt)
    }

    @Test
    fun doneWaitingFailedGroups() {
        val mark = AwayMark(left, null, mapOf("a" to "working", "b" to "idle", "c" to "idle"))
        val snap = snapshot(
            listOf(term("a", "idle", left + 10), term("b", "waiting", left + 20), term("c", "error", left + 30)),
            listOf(event("agent.completed", left + 5, "a"), event("terminal.compacted", left + 6, "b")),
        )
        val summary = computeAway(snap, mark, left + AWAY_MIN_GAP_MILLIS)!!
        assertEquals(listOf("a"), summary.done)
        assertEquals(listOf("b"), summary.waiting)
        assertEquals(listOf("c"), summary.failed)
        assertEquals(1, summary.completedAgents)
        assertEquals(listOf("b"), summary.compactIds)
        assertEquals(1, summary.countOf(AwayGroup.Compact))
    }

    @Test
    fun quietAndMissingSnapshotGiveNull() {
        val mark = AwayMark(left, null, mapOf("a" to "idle"))
        assertNull(computeAway(snapshot(listOf(term("a", "idle"))), mark, left + 1))
        assertNull(computeAway(null, mark, left + 1))
    }

    @Test
    fun partialWhenActivityStartsAfterCutoff() {
        val mark = AwayMark(left, left, mapOf("a" to "working"))
        val snap = snapshot(listOf(term("a", "waiting", left + 9)), listOf(event("job.done", left + 500)))
        assertTrue(computeAway(snap, mark, left + 1_000)!!.partial)
    }

    @Test
    fun dueNeedsThirtyMinutes() {
        val mark = AwayMark(left)
        assertFalse(awayDue(mark, left + AWAY_MIN_GAP_MILLIS - 1))
        assertTrue(awayDue(mark, left + AWAY_MIN_GAP_MILLIS))
        assertFalse(awayDue(mark, left - 1))
    }

    @Test
    fun storeJsonRoundTrip() {
        val marks = mapOf("m" to AwayMark(5, 9, mapOf("t" to "idle")), "n" to AwayMark(7))
        val encoded = FileAwayStore.encode(marks)
        assertEquals(marks["m"], FileAwayStore.markOf(encoded["m"]))
        assertEquals(marks["n"], FileAwayStore.markOf(encoded["n"]))
        assertNull(FileAwayStore.markOf(JsonPrimitive("x")))
    }
}

class AwayTrackerTest {
    private var now = 0L
    private val store = MemoryAwayStore()
    private var feeds: Map<String, AwayFeed> = emptyMap()
    private val tracker = AwayTracker(store, { feeds }, { now })

    private val idleThenWaiting = snapshot(listOf(term("a", "waiting", 100)))

    @Test
    fun leaveStoresMarksAndBackShowsOnlyAfterGap() = runTest {
        feeds = mapOf("m" to AwayFeed(snapshot(listOf(term("a", "working"))), true))
        now = 1_000
        tracker.leave()
        assertEquals(setOf("m"), store.marks.keys)
        now = 1_000 + 60_000
        tracker.back()
        assertTrue(tracker.pendingIds.isEmpty())
        assertTrue(tracker.summaries.isEmpty())
    }

    @Test
    fun backAfterGapWaitsForFreshFeedThenSummarises() = runTest {
        feeds = mapOf("m" to AwayFeed(snapshot(listOf(term("a", "working"))), true))
        now = 1_000
        tracker.leave()
        now = 1_000 + AWAY_MIN_GAP_MILLIS + 5
        feeds = mapOf("m" to AwayFeed(idleThenWaiting, false))
        tracker.back()
        assertEquals(setOf("m"), tracker.pendingIds)
        feeds = mapOf("m" to AwayFeed(idleThenWaiting, true))
        assertTrue(tracker.evaluate())
        assertEquals(listOf("a"), tracker.summaries["m"]!!.waiting)
        assertTrue(store.marks.isEmpty())
        assertTrue(tracker.dismiss("m"))
        assertTrue(tracker.summaries.isEmpty())
    }

    @Test
    fun leaveWhileShownKeepsMarkForNextTime() = runTest {
        feeds = mapOf("m" to AwayFeed(snapshot(listOf(term("a", "working"))), true))
        now = 0
        tracker.leave()
        now = AWAY_MIN_GAP_MILLIS + 1
        feeds = mapOf("m" to AwayFeed(idleThenWaiting, true))
        tracker.back()
        assertEquals(1, tracker.summaries.size)
        tracker.leave()
        assertTrue(tracker.summaries.isEmpty())
        assertEquals(setOf("m"), store.marks.keys)
    }

    @Test
    fun controllerFilterTogglesAndClears() = runTest {
        feeds = mapOf("m" to AwayFeed(snapshot(listOf(term("a", "working"))), true))
        tracker.leave()
        now = AWAY_MIN_GAP_MILLIS + 1
        feeds = mapOf("m" to AwayFeed(idleThenWaiting, true))
        val controller = AwayController(tracker) { _, _ -> }
        controller.back()
        assertNull(controller.ids("m").first())
        controller.toggle("m", AwayGroup.Waiting)
        assertEquals(setOf("a"), controller.ids("m").first())
        controller.toggle("m", AwayGroup.Waiting)
        assertNull(controller.ids("m").first())
        controller.toggle("m", AwayGroup.Waiting)
        controller.dismiss("m")
        assertNull(controller.ids("m").first())
        assertNull(controller.summary("m").first())
    }
}

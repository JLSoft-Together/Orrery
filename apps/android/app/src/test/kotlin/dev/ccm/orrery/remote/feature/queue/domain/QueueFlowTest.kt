package dev.ccm.orrery.remote.feature.queue.domain

import dev.ccm.orrery.remote.feature.queue.menuJson
import dev.ccm.orrery.remote.feature.queue.modelOf
import dev.ccm.orrery.remote.feature.queue.paneJson
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class QueueFlowTest {
    private fun flow() = QueueFlow { 1_000L }

    private fun QueueFlow.feed(vararg panes: kotlinx.serialization.json.JsonObject, live: Boolean = true) = sync(modelOf(*panes), live)

    private fun QueueFlow.phase(key: String) = slot(key)!!.phase

    @Test
    fun ordersTheFirstBatchBySinceOldestFirst() {
        val f = flow()
        f.feed(paneJson("late", since = "2026-11-27T10:30:00Z"), paneJson("old", since = "2026-11-27T09:00:00Z"), paneJson("none"))
        assertEquals(listOf("old", "late", "none"), f.open.map { it.key })
        assertEquals(3, f.total)
        assertEquals(1, f.position)
    }

    @Test
    fun aPaneThatArrivesLaterGoesToTheEnd() {
        val f = flow()
        f.feed(paneJson("a", since = "2026-11-27T10:00:00Z"))
        f.feed(paneJson("a", since = "2026-11-27T10:00:00Z"), paneJson("b", since = "2026-11-27T08:00:00Z"))
        assertEquals(listOf("a", "b"), f.open.map { it.key })
        assertEquals(2, f.total)
    }

    @Test
    fun nonWaitingSnoozedAndNonTerminalPanesAreNotQueued() {
        val f = flow()
        f.feed(paneJson("idle", rail = "idle"), paneJson("snoozed", snoozed = true), paneJson("ok"))
        assertEquals(listOf("ok"), f.open.map { it.key })
        assertEquals(1, queueCount(modelOf(paneJson("a"), paneJson("b", snoozed = true), paneJson("c", rail = "working"))))
    }

    @Test
    fun offlineSyncChangesNothing() {
        val f = flow()
        f.feed(paneJson("a"))
        assertFalse(f.feed(paneJson("b", rail = "idle"), live = false))
        assertEquals(QueuePhase.Ready, f.phase("a"))
    }

    @Test
    fun aReadyCardBecomesGoneWhenThePaneStopsWaiting() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        f.feed(paneJson("a", rail = "working"))
        assertEquals(QueuePhase.Gone, f.phase("a"))
    }

    @Test
    fun aReadyCardBecomesGoneWhenThePaneIsClosed() {
        val f = flow()
        f.feed(paneJson("a"), paneJson("b"))
        f.feed(paneJson("b"))
        assertEquals(QueuePhase.Gone, f.phase("a"))
        assertEquals(QueuePhase.Ready, f.phase("b"))
    }

    @Test
    fun aChangedMenuMakesTheCardStaleAndReloadFollowsTheNewOne() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        f.feed(paneJson("a", menu = menuJson("s2")))
        assertEquals(QueuePhase.Stale, f.phase("a"))
        f.refresh("a")
        assertEquals(QueuePhase.Ready, f.phase("a"))
        assertEquals("m:s2", f.slot("a")!!.signature)
    }

    @Test
    fun aChangedTextQuestionMakesTheCardStale() {
        val f = flow()
        f.feed(paneJson("a", question = "Name?"))
        f.feed(paneJson("a", question = "Which file?"))
        assertEquals(QueuePhase.Stale, f.phase("a"))
    }

    @Test
    fun pendingUndoIsNeverTreatedAsGone() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        f.begin("a", QueuePhase.PendingUndo)
        f.feed(paneJson("a", rail = "working"))
        assertEquals(QueuePhase.PendingUndo, f.phase("a"))
        f.feed(paneJson("b"))
        assertEquals(QueuePhase.PendingUndo, f.phase("a"))
    }

    @Test
    fun undoAfterThePaneStoppedWaitingEndsAsGone() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        f.begin("a", QueuePhase.PendingUndo)
        f.feed(paneJson("a", rail = "working"))
        f.resume("a")
        assertEquals(QueuePhase.Gone, f.phase("a"))
    }

    @Test
    fun undoWithAChangedMenuEndsAsStale() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        f.begin("a", QueuePhase.PendingUndo)
        f.feed(paneJson("a", menu = menuJson("s2")))
        f.resume("a")
        assertEquals(QueuePhase.Stale, f.phase("a"))
    }

    @Test
    fun aSnoozedCardIgnoresTheDesktopAndALateSnoozedFlagAfterUndo() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        f.begin("a", QueuePhase.Snoozed)
        f.feed(paneJson("a", menu = menuJson("s1"), snoozed = true))
        assertEquals(QueuePhase.Snoozed, f.phase("a"))
        f.slot("a")!!.phase = QueuePhase.Sending
        f.resume("a", afterUnsnooze = true)
        f.feed(paneJson("a", menu = menuJson("s1"), snoozed = true))
        assertEquals(QueuePhase.Ready, f.phase("a"))
        f.feed(paneJson("a", menu = menuJson("s1")))
        f.feed(paneJson("a", menu = menuJson("s1"), snoozed = true))
        assertEquals(QueuePhase.Gone, f.phase("a"))
    }

    @Test
    fun skipHidesACardForTheRunAndReviewBringsItBack() {
        val f = flow()
        f.feed(paneJson("a"), paneJson("b"))
        f.skip("a")
        assertEquals("b", f.current!!.key)
        assertEquals(1, f.skippedCount)
        assertEquals(1, f.position)
        f.remove("b")
        assertNull(f.current)
        f.reviewSkipped()
        assertEquals("a", f.current!!.key)
        assertEquals(0, f.skippedCount)
    }

    @Test
    fun aSentCardIsReplacedWhenTheSamePaneAsksSomethingNew() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        val first = f.slot("a")!!
        f.begin("a", QueuePhase.Sent)
        f.feed(paneJson("a", menu = menuJson("s1")))
        assertSame(first, f.slot("a"))
        f.remove("a")
        f.feed(paneJson("a", menu = menuJson("s1")))
        assertSame(first, f.slot("a"))
        f.feed(paneJson("a", menu = menuJson("s2")))
        assertNotSame(first, f.slot("a"))
        assertEquals("a", f.current!!.key)
        assertEquals(2, f.total)
    }

    @Test
    fun aSnoozedCardRetiredByTheDriverIsReplacedWhenThePaneReturns() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        val first = f.slot("a")!!
        f.begin("a", QueuePhase.Snoozed)
        f.remove("a")
        f.feed(paneJson("a", menu = menuJson("s1"), snoozed = true))
        assertSame(first, f.slot("a"))
        f.feed(paneJson("a", menu = menuJson("s1")))
        assertNotSame(first, f.slot("a"))
        assertEquals(QueuePhase.Ready, f.current!!.phase)
    }

    @Test
    fun aCardRetiredWhileSendingIsReplacedWhenThePaneIsACandidate() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        val first = f.slot("a")!!
        f.begin("a", QueuePhase.Sending)
        f.remove("a")
        f.feed(paneJson("a", menu = menuJson("s1")))
        assertNotSame(first, f.slot("a"))
        assertEquals(QueuePhase.Ready, f.current!!.phase)
    }

    @Test
    fun anUnsureCardWaitsForTheDesktopToSettle() {
        val f = flow()
        f.feed(paneJson("a", menu = menuJson("s1")))
        f.begin("a", QueuePhase.Unsure)
        assertTrue(f.slot("a")!!.canResend)
        assertFalse(f.slot("a")!!.actionable)
        f.feed(paneJson("a", menu = menuJson("s1")))
        assertEquals(QueuePhase.Unsure, f.phase("a"))
        f.feed(paneJson("a", menu = menuJson("s2")))
        assertEquals(QueuePhase.Stale, f.phase("a"))
        f.begin("a", QueuePhase.Unsure)
        f.feed(paneJson("a", rail = "working"))
        assertEquals(QueuePhase.Gone, f.phase("a"))
    }

    @Test
    fun positionCountsAnsweredCardsNotSkippedOnes() {
        val f = flow()
        f.feed(paneJson("a"), paneJson("b"), paneJson("c"))
        f.skip("a")
        f.skip("b")
        assertEquals("c", f.current!!.key)
        assertEquals(1, f.position)
        assertEquals(3, f.total)
        f.remove("c")
        assertEquals(2, f.position)
    }

    @Test
    fun skippedCountLeavesOutCardsThatAreGone() {
        val f = flow()
        f.feed(paneJson("a"), paneJson("b"))
        f.skip("a")
        assertEquals(1, f.skippedCount)
        f.feed(paneJson("a", rail = "working"), paneJson("b"))
        assertEquals(QueuePhase.Gone, f.phase("a"))
        assertEquals(0, f.skippedCount)
    }

    @Test
    fun parseKeepsQuestionAndSnoozedAndCapsTheQuestion() {
        val long = "x".repeat(500)
        val ws = modelOf(paneJson("a", question = long, snoozed = true), paneJson("b"))
        val a = ws.panes.first { it.key == "a" }
        assertEquals(QUEUE_QUESTION_MAX, a.question!!.length)
        assertTrue(a.snoozed)
        val b = ws.panes.first { it.key == "b" }
        assertNull(b.question)
        assertFalse(b.snoozed)
    }

    @Test
    fun sinceFallsBackToTheMenuSinceMillis() {
        val menu = kotlinx.serialization.json.buildJsonObject {
            for ((k, v) in menuJson("s1")) put(k, v)
            put("since", kotlinx.serialization.json.JsonPrimitive(5_000L))
        }
        val pane = modelOf(paneJson("a", menu = menu)).panes.single()
        assertEquals(5_000L, queueSince(pane))
        assertEquals(1_700_000_000_000L, parseIsoMillis("2023-11-14T22:13:20Z"))
        assertNull(parseIsoMillis("nope"))
    }

    @Test
    fun nudgeCountsOthersAndMine() {
        val ws = modelOf(paneJson("a"), paneJson("b"), paneJson("c"))
        val counts = queueNudgeCounts(ws, "a")
        assertEquals(2, counts.others)
        assertTrue(counts.visible)
        assertFalse(queueNudgeCounts(modelOf(paneJson("a")), "a").visible)
    }

    @Test
    fun choicesKeepOnlyPlainItems() {
        val menu = kotlinx.serialization.json.buildJsonObject {
            put("sig", kotlinx.serialization.json.JsonPrimitive("s1"))
            put("kind", kotlinx.serialization.json.JsonPrimitive("ask"))
            put(
                "items",
                kotlinx.serialization.json.buildJsonArray {
                    add(kotlinx.serialization.json.buildJsonObject { put("index", kotlinx.serialization.json.JsonPrimitive(1)); put("label", kotlinx.serialization.json.JsonPrimitive("A")); put("checked", kotlinx.serialization.json.JsonPrimitive(false)) })
                    add(kotlinx.serialization.json.buildJsonObject { put("index", kotlinx.serialization.json.JsonPrimitive(2)); put("label", kotlinx.serialization.json.JsonPrimitive("Other")); put("other", kotlinx.serialization.json.JsonPrimitive(true)) })
                },
            )
        }
        assertTrue(queueChoices(modelOf(paneJson("a", menu = menu)).panes.single()).isEmpty())
        assertEquals(2, queueChoices(modelOf(paneJson("a", menu = menuJson("s1"))).panes.single()).size)
    }
}

package dev.ccm.orrery.remote.feature.notify

import dev.ccm.orrery.remote.feature.notify.domain.WAITING_STALE_MS
import dev.ccm.orrery.remote.feature.notify.domain.WaitingState
import dev.ccm.orrery.remote.feature.notify.domain.WaitingView
import dev.ccm.orrery.remote.feature.notify.domain.applyWaiting
import dev.ccm.orrery.remote.feature.notify.domain.cutLabel
import dev.ccm.orrery.remote.feature.notify.domain.displayOf
import dev.ccm.orrery.remote.feature.notify.domain.nextRefresh
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class WaitingStateTest {
    @Test
    fun olderUpdateIsIgnoredAndLabelsAreCut() {
        val now = WaitingState(count = 2, labels = listOf("a"), at = 100)
        assertNull(applyWaiting(now, 5, listOf("x"), 50))
        val next = applyWaiting(now, 5000, listOf("  one  ", "", "a label longer than twenty four chars", "three"), 200)!!
        assertEquals(999, next.count)
        assertEquals(listOf("one", "a label longer than twen"), next.labels)
        assertEquals(emptyList<String>(), applyWaiting(now, 0, listOf("x"), 300)!!.labels)
        assertEquals("🙂".repeat(24), cutLabel("🙂".repeat(30)))
    }

    @Test
    fun displayIsPausedFreshOrStale() {
        val s = WaitingState(count = 3, labels = listOf("a"), at = 1_000)
        assertEquals(WaitingView.Fresh, displayOf(s, 2_000).view)
        assertTrue(displayOf(s, 2_000).active)
        assertEquals(WaitingView.Stale, displayOf(s, 1_000 + WAITING_STALE_MS + 1).view)
        val paused = displayOf(s.copy(pausedUntil = 5_000), 2_000)
        assertEquals(WaitingView.Paused, paused.view)
        assertFalse(paused.active)
        assertEquals(WaitingView.Stale, displayOf(WaitingState(), 2_000).view)
        assertFalse(displayOf(s.copy(count = 0), 2_000).active)
    }

    @Test
    fun nextRefreshIsEarliestOfStaleAndPauseEnd() {
        val s = WaitingState(count = 1, at = 1_000, pausedUntil = 10_000)
        assertEquals(11_000L, nextRefresh(s, 2_000))
        assertEquals(1_000 + WAITING_STALE_MS + 1000, nextRefresh(s, 20_000))
        assertNull(nextRefresh(WaitingState(), 2_000))
    }
}

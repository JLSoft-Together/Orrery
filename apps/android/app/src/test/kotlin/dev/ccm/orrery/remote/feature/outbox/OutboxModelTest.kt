package dev.ccm.orrery.remote.feature.outbox

import dev.ccm.orrery.remote.feature.outbox.domain.OUTBOX_TTL_MILLIS
import dev.ccm.orrery.remote.feature.outbox.domain.OutboxEntry
import dev.ccm.orrery.remote.feature.outbox.domain.PendingKind
import dev.ccm.orrery.remote.feature.outbox.domain.StoredState
import dev.ccm.orrery.remote.feature.outbox.domain.Verdict
import dev.ccm.orrery.remote.feature.outbox.domain.paneMarkerOf
import dev.ccm.orrery.remote.feature.outbox.domain.pendingKindOf
import dev.ccm.orrery.remote.feature.outbox.domain.sendableText
import dev.ccm.orrery.remote.feature.outbox.domain.verdictOf
import dev.ccm.orrery.remote.remote.role.DeviceRole
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class OutboxModelTest {
    private fun entry(
        text: String = "hi",
        marker: Long = 5,
        createdAt: Long = 1_000,
        state: StoredState = StoredState.Queued,
    ) = OutboxEntry(1, "m", "p1", marker, text, createdAt, state)

    @Test
    fun sameTurnAndFreshAndAllowedSends() {
        assertEquals(Verdict.Send, verdictOf(entry(), 2_000, DeviceRole.Chat, 5))
    }

    @Test
    fun differentTurnIsHeldNotSent() {
        assertEquals(Verdict.TurnChanged, verdictOf(entry(), 2_000, DeviceRole.Full, 9))
    }

    @Test
    fun ownerForcedGoesEvenWhenTheTurnChanged() {
        assertEquals(Verdict.Send, verdictOf(entry(state = StoredState.Forced), 2_000, DeviceRole.Full, 9))
    }

    @Test
    fun heldStaysHeldEvenIfTheMarkerComesBack() {
        assertEquals(Verdict.TurnChanged, verdictOf(entry(state = StoredState.Held), 2_000, DeviceRole.Full, 5))
    }

    @Test
    fun olderThanThirtyMinutesExpiresEvenWhenForced() {
        val old = entry(state = StoredState.Forced)
        assertEquals(Verdict.Expired, verdictOf(old, 1_000 + OUTBOX_TTL_MILLIS + 1, DeviceRole.Full, 5))
        assertEquals(Verdict.Send, verdictOf(old, 1_000 + OUTBOX_TTL_MILLIS, DeviceRole.Full, 5))
    }

    @Test
    fun roleIsCheckedAgainViewCannotChatAndChatCannotShell() {
        assertEquals(Verdict.NeedsRole, verdictOf(entry(), 2_000, DeviceRole.View, 5))
        assertEquals(Verdict.NeedsRole, verdictOf(entry(text = "!ls"), 2_000, DeviceRole.Chat, 5))
        assertEquals(Verdict.Send, verdictOf(entry(text = "!ls"), 2_000, DeviceRole.Full, 5))
    }

    @Test
    fun unknownPaneWaitsAndFailedIsSkipped() {
        assertEquals(Verdict.PaneUnknown, verdictOf(entry(), 2_000, DeviceRole.Full, null))
        assertEquals(Verdict.Skip, verdictOf(entry(state = StoredState.Failed), 2_000, DeviceRole.Full, 5))
    }

    @Test
    fun markerReadsInboxSinceThenMenuSinceThenZero() {
        val inbox = 1_700_000_000_000L
        assertEquals(inbox, paneMarkerOf(workspace(mapOf("p1" to inbox), mapOf("p1" to 77)), "p1"))
        assertEquals(77L, paneMarkerOf(workspace(mapOf("p1" to 0), mapOf("p1" to 77)), "p1"))
        assertEquals(0L, paneMarkerOf(workspace(mapOf("p1" to 0)), "p1"))
        assertNull(paneMarkerOf(workspace(mapOf("p1" to 0)), "other"))
        assertNull(paneMarkerOf(null, "p1"))
    }

    @Test
    fun pendingKindFollowsStateAgeAndRole() {
        assertEquals(PendingKind.Waiting, pendingKindOf(entry(), 2_000, DeviceRole.Full))
        assertEquals(PendingKind.Held, pendingKindOf(entry(state = StoredState.Held), 2_000, DeviceRole.Full))
        assertEquals(PendingKind.Failed, pendingKindOf(entry(state = StoredState.Failed), 2_000, DeviceRole.Full))
        assertEquals(PendingKind.Expired, pendingKindOf(entry(), 2_000 + OUTBOX_TTL_MILLIS, DeviceRole.Full))
        assertEquals(PendingKind.NeedsRole, pendingKindOf(entry(), 2_000, DeviceRole.View))
    }

    @Test
    fun onlyTrimmedNonEmptyTextWithinTheLimitIsQueued() {
        assertEquals("a b", sendableText("  a b \n"))
        assertNull(sendableText("   "))
        assertNull(sendableText("x".repeat(2001)))
    }
}

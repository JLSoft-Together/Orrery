package dev.ccm.orrery.remote.remote.store

import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SizeNotesAndChatLastTest {
    private fun snapshotEvent(trimmed: String?): String {
        val tail = if (trimmed == null) "" else ""","trimmed":$trimmed"""
        return """{"t":"snapshot","seq":3,"data":{"terminals":[],"agents":[],"activity":[]}$tail}"""
    }

    @Test
    fun snapshotReadsTheTrimmedNoteAndIgnoresEmptyOrJunk() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(j(snapshotEvent("""{"activity":12,"agents":3,"text":true}""")))
        assertEquals(SnapshotTrim(activity = 12, agents = 3, text = true), h.v.trimmed)
        h.s.handleEvent(j(snapshotEvent("""{"activity":0,"agents":-1}""")))
        assertNull(h.v.trimmed)
        h.s.handleEvent(j(snapshotEvent("\"junk\"")))
        assertNull(h.v.trimmed)
        h.s.handleEvent(j(snapshotEvent(null)))
        assertNull(h.v.trimmed)
    }

    @Test
    fun limitEventSetsTheNoticeAndTheNextSnapshotClearsIt() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(j("""{"t":"limit","what":"snapshot","bytes":2000000,"max":1048576}"""))
        assertEquals(SizeLimit(what = "snapshot", bytes = 2000000, max = 1048576), h.v.limit)
        assertNull(h.v.snapshot)
        h.s.handleEvent(j("""{"t":"limit","bytes":5}"""))
        assertEquals("snapshot", h.v.limit?.what)
        h.s.handleEvent(j("""{"t":"limit","what":"x"}"""))
        assertEquals(SizeLimit.DEFAULT_MAX, h.v.limit?.max)
        h.s.handleEvent(j(snapshotEvent(null)))
        assertNull(h.v.limit)
    }

    @Test
    fun resyncReplyErrorLimitBecomesTheNotice() = runTest {
        val h = StoreHarness(backgroundScope, failWith = RemoteCommandException("limit"))
        h.s.resync()
        assertEquals(listOf("resync"), h.sentTypes())
        assertEquals("snapshot", h.v.limit?.what)
        val other = StoreHarness(backgroundScope, failWith = RemoteCommandException("timeout"))
        other.s.resync()
        assertNull(other.v.limit)
    }

    @Test
    fun chatLastFullReplacesPartialUpsertsNullTextRemoves() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(
            j("""{"t":"chat.last","full":true,"items":[{"paneKey":"a","text":"one","at":1763600000000},{"paneKey":"b","text":"two"}]}"""),
        )
        assertEquals(listOf("a", "b"), h.v.chatLast.keys.toList())
        assertEquals(1763600000000L, h.v.chatLast["a"]!!.atMillis)
        h.s.handleEvent(j("""{"t":"chat.last","items":[{"paneKey":"a","text":null},{"paneKey":"c","text":"three"}]}"""))
        assertEquals(setOf("b", "c"), h.v.chatLast.keys)
        assertFalse(h.v.chatEnabled)
        h.s.handleEvent(j("""{"t":"hello","chat":1}"""))
        assertTrue(h.v.chatEnabled)
    }

    @Test
    fun liveSetIsActivePlusOpenMinusRevokedAndUnknown() {
        fun mk(id: String, revoked: Boolean = false) =
            Machine(id = id, name = id.uppercase(), mkey = ByteArray(32), pairedAt = 1, revoked = revoked)
        val machines = listOf(mk("a"), mk("b"), mk("r", revoked = true))
        assertEquals(setOf("a", "b"), liveMachineIds(machines, active = "a", open = setOf("b", "r", "zz")))
        assertTrue(liveMachineIds(machines, active = null, open = emptySet()).isEmpty())
        val d = diffLive(setOf("a"), setOf("b"))
        assertEquals(setOf("b"), d.connect)
        assertEquals(setOf("a"), d.disconnect)
        assertTrue(diffLive(setOf("a"), setOf("a")).isEmpty)
    }
}

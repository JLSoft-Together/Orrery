package dev.ccm.orrery.remote.remote.store

import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MachineStoreEventsTest {
    @Test
    fun snapshotThenContiguousEventsAreAppliedInOrder() = runTest {
        val h = StoreHarness(backgroundScope).apply { snapshot() }
        assertEquals(5L, h.v.seq)
        assertFalse(h.v.stale)
        h.events(
            6,
            """[{"type":"terminal.updated","payload":{"id":"t1","title":"renamed"}},
            {"type":"terminal.created","payload":{"id":"t2","title":"two"}}]""",
        )
        assertEquals(6L, h.v.seq)
        assertEquals(listOf("renamed", "two"), h.terminals().map { it.text("title") })
        assertEquals("idle", h.terminals().first().text("status"))
        h.events(
            7,
            """[{"type":"terminal.removed","payload":{"id":"t1"}},{"type":"activity","payload":{"id":"a1"}}]""",
        )
        assertEquals(1, h.terminals().size)
        assertEquals(1, (h.v.snapshot!!["activity"] as JsonArray).size)
        assertTrue(h.sent.isEmpty())
    }

    @Test
    fun eventsGiveANewSnapshotObject() = runTest {
        val h = StoreHarness(backgroundScope).apply { snapshot() }
        val before = h.v.snapshot
        h.events(6, """[{"type":"terminal.updated","payload":{"id":"t1","statusSince":"2026-11-20T03:43:31.022Z"}}]""")
        assertNotSame(before, h.v.snapshot)
        assertNotNull(h.terminals().first().field("statusSince"))
        assertEquals("one", (before!!["terminals"] as JsonArray).first().text("title"))
        assertNull((before["terminals"] as JsonArray).first().field("statusSince"))
    }

    @Test
    fun aSeqGapRequestsExactlyOneResyncAndSkipsTheEvents() = runTest {
        val h = StoreHarness(backgroundScope).apply { snapshot() }
        h.events(8, """[{"type":"terminal.updated","payload":{"id":"t1","title":"lost"}}]""")
        h.events(9, """[{"type":"terminal.updated","payload":{"id":"t1","title":"lost2"}}]""")
        assertEquals(listOf("resync"), h.sentTypes())
        assertEquals("one", h.terminals().first().text("title"))
        assertEquals(5L, h.v.seq)
        h.snapshot(seq = 9)
        assertEquals(9L, h.v.seq)
        h.events(12, "[]")
        assertEquals(2, h.sent.size)
    }

    @Test
    fun oldOrDuplicateSeqIsIgnoredDirectMessagesSkipSeq() = runTest {
        val h = StoreHarness(backgroundScope).apply { snapshot() }
        h.events(5, """[{"type":"terminal.updated","payload":{"id":"t1","title":"dup"}}]""")
        assertEquals("one", h.terminals().first().text("title"))
        h.events(99, """[{"type":"terminal.updated","payload":{"id":"t1","title":"direct"}}]""", direct = true)
        assertEquals("direct", h.terminals().first().text("title"))
        assertEquals(5L, h.v.seq)
        assertTrue(h.sent.isEmpty())
    }

    @Test
    fun eventsBeforeAnySnapshotTriggerAResync() = runTest {
        val h = StoreHarness(backgroundScope)
        h.events(1, """[{"type":"terminal.removed","payload":{"id":"x"}}]""")
        assertEquals(listOf("resync"), h.sentTypes())
    }

    @Test
    fun activityIsCappedAt500Entries() = runTest {
        val h = StoreHarness(backgroundScope).apply { snapshot() }
        val items = (0 until 520).joinToString(",", "[", "]") { """{"type":"activity","payload":{"id":"a$it"}}""" }
        h.events(6, items)
        val list = h.v.snapshot!!["activity"] as JsonArray
        assertEquals(500, list.size)
        assertEquals("a20", list.first().text("id"))
    }

    @Test
    fun monitorReducerCoversFieldEvents() {
        val base = j("""{"usage":{"buckets":[1],"plan":"pro"},"agents":[{"id":"a","s":1}],"peerLinks":[]}""")
        val events = Json.parse(
            """[{"type":"usage.updated","payload":{"buckets":[2]}},
            {"type":"agent.updated","payload":{"id":"a","s":2}},
            {"type":"agent.updated","payload":{"id":"zz","s":9}},
            {"type":"link.created","payload":{"id":"l1"}},
            {"type":"link.removed","payload":{"id":"l1"}},
            {"type":"favorites.updated","payload":{"favorites":["x"]}},
            {"type":"sessions.loading","payload":{"loading":true}},
            {"type":"limits.updated","payload":{"five":1}},
            {"type":"unknown","payload":{}},
            {"type":"terminal.updated","payload":{"id":"t"}}]""",
        )
        val out = MonitorReducer.apply(base, events)
        assertEquals(j("""{"buckets":[2],"plan":"pro"}"""), out["usage"])
        assertEquals(JsonPrimitive(2), (out["agents"] as JsonArray).single().field("s"))
        assertEquals(0, (out["peerLinks"] as JsonArray).size)
        assertEquals(JsonPrimitive(true), out["loading"])
        assertEquals(j("""{"five":1}"""), out["limits"])
        assertNull(out["terminals"])
        assertEquals(listOf("usage", "agents", "peerLinks", "favorites", "loading", "limits"), out.keys.toList())
    }

    @Test
    fun leavingTheReadyStateMarksDataStaleSnapshotClearsIt() = runTest {
        val h = StoreHarness(backgroundScope).apply { snapshot() }
        assertFalse(h.v.stale)
        h.s.onLink(LinkState(status = LinkStatus.Reconnecting))
        assertTrue(h.v.stale)
        assertNotNull(h.v.snapshot)
        h.snapshot(seq = 1)
        assertFalse(h.v.stale)
    }

    @Test
    fun helloReplyIsKeptWithoutReplyFields() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(j("""{"t":"hello","re":"c1","ok":true,"name":"Studio","version":"2.3.0"}"""))
        assertEquals(j("""{"t":"hello","name":"Studio","version":"2.3.0"}"""), h.v.hello)
    }

    @Test
    fun helloCapsAreCappedAndFiltered() = runTest {
        val h = StoreHarness(backgroundScope)
        val caps = (0 until 40).joinToString(",", "[", "]") { "\"c$it\"" }
        h.s.handleEvent(j("""{"t":"hello","caps":$caps}"""))
        assertTrue(h.s.hasCap("c31"))
        assertFalse(h.s.hasCap("c32"))
        h.s.handleEvent(j("""{"t":"hello","caps":["", 3, "queue"]}"""))
        assertTrue(h.v.hasCap("queue"))
        assertFalse(h.v.hasCap(""))
    }

    @Test
    fun remoteCommandExceptionKeepsCodeAndDetail() {
        val error = RemoteCommandException("busy", "x")
        assertEquals("busy", error.code)
        assertTrue(error.toString().contains("busy"))
    }

    private object Json {
        fun parse(text: String): JsonArray = kotlinx.serialization.json.Json.parseToJsonElement(text) as JsonArray
    }
}

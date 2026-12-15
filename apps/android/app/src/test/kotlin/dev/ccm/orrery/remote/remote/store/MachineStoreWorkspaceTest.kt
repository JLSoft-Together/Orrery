package dev.ccm.orrery.remote.remote.store

import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class MachineStoreWorkspaceTest {
    private fun wsSnapshot(rev: Int) =
        j("""{"t":"ws.snapshot","rev":$rev,"closedCount":0,"tabs":[{"key":"a","name":"one","panes":[{"key":"p1","title":"claude"}]}]}""")

    private fun StoreHarness.firstTabName(): String? = v.tabs.first().text("name")

    @Test
    fun wsPatchAppliesJsonPatchOnTheNextRev() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(wsSnapshot(1))
        h.s.handleEvent(
            j(
                """{"t":"ws.patch","rev":2,"ops":[{"op":"replace","path":"/tabs/0/name","value":"renamed"},
                {"op":"add","path":"/tabs/0/panes/-","value":{"key":"p2"}}]}""",
            ),
        )
        assertEquals(2L, h.v.wsRev)
        assertEquals("renamed", h.firstTabName())
        assertEquals(2, (h.v.tabs.first().field("panes") as JsonArray).size)
        assertEquals(JsonPrimitive(2), h.v.workspace!!["rev"])
        assertTrue(h.sent.isEmpty())
    }

    @Test
    fun wsPatchWithARevGapOrBadOpAsksWsGetOnce() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(wsSnapshot(1))
        h.s.handleEvent(j("""{"t":"ws.patch","rev":5,"ops":[]}"""))
        h.s.handleEvent(j("""{"t":"ws.patch","rev":6,"ops":[{"op":"remove","path":"/nope"}]}"""))
        assertEquals(listOf("ws.get"), h.sentTypes())
        assertEquals(1L, h.v.wsRev)
        h.s.handleEvent(wsSnapshot(6))
        h.s.handleEvent(j("""{"t":"ws.patch","rev":7,"ops":[{"op":"remove","path":"/nope"}]}"""))
        assertEquals(2, h.sent.size)
    }

    @Test
    fun wsPatchWithBaseAppliesOnlyOnTheCurrentRev() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(wsSnapshot(1))
        h.s.handleEvent(j("""{"t":"ws.patch","base":1,"rev":3,"ops":[{"op":"replace","path":"/tabs/0/name","value":"jumped"}]}"""))
        assertEquals(3L, h.v.wsRev)
        assertEquals("jumped", h.firstTabName())
        h.s.handleEvent(j("""{"t":"ws.patch","base":2,"rev":4,"ops":[{"op":"replace","path":"/tabs/0/name","value":"lost"}]}"""))
        assertEquals(3L, h.v.wsRev)
        assertEquals("jumped", h.firstTabName())
        assertEquals(listOf("ws.get"), h.sentTypes())
    }

    @Test
    fun staleWsPatchIsIgnored() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(wsSnapshot(3))
        h.s.handleEvent(j("""{"t":"ws.patch","rev":3,"ops":[{"op":"replace","path":"/tabs/0/name","value":"x"}]}"""))
        assertEquals("one", h.firstTabName())
        assertTrue(h.sent.isEmpty())
    }

    @Test
    fun wsPatchBeforeAnySnapshotAsksWsGetAndAFailedGetCanRetry() = runTest {
        val h = StoreHarness(backgroundScope, failWith = IllegalStateException("offline"))
        h.s.handleEvent(j("""{"t":"ws.patch","rev":2,"ops":[]}"""))
        h.s.handleEvent(j("""{"t":"ws.patch","rev":3,"ops":[]}"""))
        assertEquals(listOf("ws.get", "ws.get"), h.sentTypes())
    }

    @Test
    fun confirmAskLives60SecondsAndAnswerSendsConfirmAnswer() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(j("""{"t":"confirm.ask","cid":"c1","title":"Close pane?","ok":"Close","cancel":"Keep"}"""))
        h.s.handleEvent(j("""{"t":"confirm.ask","cid":"c2","title":"Other","ok":"Yes","cancel":"No"}"""))
        assertEquals(listOf("c1", "c2"), h.v.confirms.map { it.cid })
        backgroundScope.launch { h.s.answerConfirm("c1", true) }
        runCurrent()
        assertEquals(listOf("c2"), h.v.confirms.map { it.cid })
        assertEquals(j("""{"t":"confirm.answer","cid":"c1","ok":true}"""), h.sent.single())
        advanceTimeBy(59_000)
        runCurrent()
        assertEquals(1, h.v.confirms.size)
        advanceTimeBy(2_000)
        runCurrent()
        assertTrue(h.v.confirms.isEmpty())
    }

    @Test
    fun confirmDefaultsAndReplaceSameCid() = runTest {
        val h = StoreHarness(backgroundScope)
        h.s.handleEvent(j("""{"t":"confirm.ask","cid":"c1","title":"A"}"""))
        h.s.handleEvent(j("""{"t":"confirm.ask","cid":"c1","title":"B","detail":"d"}"""))
        val ask = h.v.confirms.single()
        assertEquals("B", ask.title)
        assertEquals("d", ask.detail)
        assertEquals("OK", ask.ok)
        assertEquals("Cancel", ask.cancel)
        assertEquals(FIXED_NOW, ask.receivedAt)
    }
}

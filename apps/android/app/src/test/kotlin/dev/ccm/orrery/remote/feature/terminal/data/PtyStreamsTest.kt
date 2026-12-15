package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.feature.terminal.api.TerminalLimits
import dev.ccm.orrery.remote.remote.connection.json
import dev.ccm.orrery.remote.remote.session.stringOf
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.intOrNull
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class PtyStreamsTest {
    @Test
    fun attachSendsPtyAttachAndRoutesOutputByStream() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1")
        val b = bed.attach("s2")
        val gotA = bed.collect(a)
        val gotB = bed.collect(b)
        val attaches = bed.commands.filter { it.stringOf("t") == "pty.attach" }
        assertEquals(listOf(1, 2), attaches.map { (it["stream"] as JsonPrimitive).intOrNull })
        assertEquals("s1", attaches.first().stringOf("sessionId"))
        assertEquals(80, (attaches.first()["cols"] as JsonPrimitive).intOrNull)
        bed.server.pushPty(2, "two".utf8())
        bed.server.pushPty(1, "one".utf8())
        bed.server.pushPty(9, "stray".utf8())
        bed.tick()
        assertEquals(listOf("out:one"), gotA)
        assertEquals(listOf("out:two"), gotB)
    }

    @Test
    fun atMostFourAttachmentsTheFifthIsRefusedWithLimit() = runTest {
        val bed = ptyBed()
        repeat(TerminalLimits.MAX_ATTACH) { bed.attach("s$it") }
        try {
            bed.attach("s5")
            fail("expected limit")
        } catch (error: RemoteCommandException) {
            assertEquals("limit", error.code)
        }
        assertEquals(4, bed.pty.attachments.size)
    }

    @Test
    fun inputGoesOutAsKindTwoAndIsCoalescedInsideThirtyMillis() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1")
        val echoed = bed.collect(a)
        bed.pty.input(a, "l".utf8())
        bed.pty.input(a, "s".utf8())
        bed.pty.input(a, " -".utf8())
        assertEquals(listOf("l"), bed.inputs())
        bed.tick(35)
        assertEquals(listOf("l", "s -"), bed.inputs())
        bed.tick(100)
        bed.pty.input(a, "x".utf8())
        assertEquals(listOf("l", "s -", "x"), bed.inputs())
        bed.tick()
        assertEquals("out:echo:l", echoed.first())
    }

    @Test
    fun claimIsSetOnlyWhenTheCallerAsksAlsoWhenCoalesced() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1")
        bed.pty.input(a, "a".utf8(), claim = true)
        bed.pty.input(a, "b".utf8())
        bed.pty.input(a, "c".utf8(), claim = true)
        bed.tick(35)
        bed.pty.input(a, "d".utf8())
        bed.tick(100)
        bed.pty.input(a, "e".utf8())
        assertEquals(listOf("a", "bc", "d", "e"), bed.inputs())
        assertEquals(listOf(true, true, false, false), bed.server.ptyClaims)
    }

    @Test
    fun detachSendsItsCommandAndFreesTheSlotNoPtyResize() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1")
        bed.pty.input(a, "ls".utf8(), claim = true)
        bed.tick()
        assertEquals(0, bed.count("pty.resize"))
        bed.pty.detach(a)
        assertTrue(bed.count("pty.detach") > 0)
        assertTrue(bed.pty.attachments.isEmpty())
    }

    @Test
    fun bytesAndPtyEventsOfABurstReachThePaneInArrivalOrder() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1")
        val got = bed.collect(a)
        val server = bed.server
        for (round in 0 until 3) {
            server.pushPty(1, "old$round".utf8())
            server.pushJson(json("t" to "pty.resized", "stream" to 1, "cols" to 40, "rows" to 10))
            server.pushJson(json("t" to "pty.snapshot", "stream" to 1, "cols" to 40, "rows" to 10, "gen" to round, "data" to "s"))
            server.pushPty(1, "new$round".utf8())
        }
        bed.tick()
        val expected = (0 until 3).flatMap { listOf("out:old$it", "pty.resized", "pty.snapshot", "out:new$it") }
        assertEquals(expected, got)
    }

    @Test
    fun attachAsksForPtySnapshotAndASnapshotReplacesTheTail() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1", pane = "paneA")
        val attach = bed.commands.first { it.stringOf("t") == "pty.attach" }
        assertEquals(listOf("pty.snapshot"), (attach["caps"] as JsonArray).map { (it as JsonPrimitive).content })
        val got = bed.collect(a)
        bed.server.pushPty(1, "old bytes".utf8())
        bed.server.pushJson(json("t" to "pty.snapshot", "stream" to 1, "cols" to 80, "rows" to 19, "gen" to 1, "data" to "line-1\r\nline-2"))
        bed.server.pushPty(1, "\r\nline-3".utf8())
        bed.tick()
        assertEquals(listOf("pty.snapshot"), got.filter { !it.startsWith("out:") })
        assertEquals("line-1\r\nline-2\r\nline-3", a.tail.toString(Charsets.UTF_8))
    }

    @Test
    fun initialTailIsTheFirstOutputAndCountsInTails() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1", pane = "paneA", tail = "cached".utf8())
        val got = bed.collect(a)
        bed.server.pushPty(1, "+live".utf8())
        bed.tick()
        assertEquals(listOf("out:cached", "out:+live"), got)
        assertArrayEquals("cached+live".utf8(), bed.pty.tails()["paneA"])
    }

    @Test
    fun tailKeepsTheLastBytesUnderTheCap() {
        val cap = 8
        var tail = ByteArray(0)
        tail = PtyAttachment.appendCapped(tail, "abcdef".utf8(), cap)
        tail = PtyAttachment.appendCapped(tail, "ghij".utf8(), cap)
        assertEquals("cdefghij", tail.toString(Charsets.UTF_8))
        tail = PtyAttachment.appendCapped(tail, "0123456789".utf8(), cap)
        assertEquals("23456789", tail.toString(Charsets.UTF_8))
        assertFalse(tail.isEmpty())
    }
}

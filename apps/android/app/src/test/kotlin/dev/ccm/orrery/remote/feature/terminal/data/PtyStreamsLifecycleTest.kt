package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.feature.terminal.api.TerminalLimits
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalModel
import dev.ccm.orrery.remote.remote.connection.json
import dev.ccm.orrery.remote.remote.session.stringOf
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.intOrNull
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class PtyStreamsLifecycleTest {
    @Test
    fun backgroundDetachesEveryPaneForegroundAttachesThemAgain() = runTest {
        val bed = ptyBed()
        bed.attach("s1")
        bed.attach("s2")
        bed.pty.suspendAll()
        assertEquals(2, bed.count("pty.detach"))
        bed.pty.resumeAll()
        assertEquals(4, bed.count("pty.attach"))
    }

    @Test
    fun afterAReconnectEveryAttachmentIsAttachedAgainOnTheNewSession() = runTest {
        val bed = ptyBed()
        bed.attach("s1")
        bed.server.serverClose(null)
        bed.tick(2_000)
        assertEquals(2, bed.rig.servers.size)
        val attaches = bed.commands.filter { it.stringOf("t") == "pty.attach" }
        assertEquals(1, attaches.size)
        assertEquals(1, (attaches.single()["stream"] as JsonPrimitive).intOrNull)
        assertEquals("s1", attaches.single().stringOf("sessionId"))
    }

    @Test
    fun ptyReadyClearsTheTailOverflowReattachesTailIsCapped() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1", pane = "paneA")
        val events = bed.collect(a)
        bed.server.pushPty(1, ByteArray(TerminalLimits.TAIL_BYTES - 10))
        bed.server.pushPty(1, ByteArray(100) { 65 })
        bed.tick()
        assertEquals(TerminalLimits.TAIL_BYTES, a.tail.size)
        assertEquals(65.toByte(), a.tail.last())
        assertEquals(TerminalLimits.TAIL_BYTES, bed.pty.tails()["paneA"]!!.size)
        bed.server.pushJson(json("t" to "pty.ready", "stream" to 1, "cols" to 80, "rows" to 24))
        bed.tick()
        assertTrue(a.tail.isEmpty())
        val before = bed.count("pty.attach")
        bed.server.pushJson(json("t" to "pty.overflow", "stream" to 1))
        bed.tick()
        assertEquals(listOf("pty.ready", "pty.overflow"), events.filter { !it.startsWith("out:") })
        assertEquals(before + 1, bed.count("pty.attach"))
    }

    @Test
    fun overflowInTheMiddleOf3000LinesReattachesAndKeepsEveryLineOnce() = runTest {
        val bed = ptyBed()
        val server = bed.server.also { it.hub = true }
        val a = bed.attach("s1")
        val pane = PaneTerminal(bed.pty, a, TerminalModel(80, 24, 5000), backgroundScope, StandardTestDispatcher(testScheduler))
        server.pushJson(json("t" to "pty.ready", "stream" to 1, "cols" to 80, "rows" to 24))
        bed.tick()
        for (n in 1..3000) {
            server.pushPty(1, "$n\r\n".utf8())
            if (n == 1962 || n == 2500) server.hubOverflow(1)
            if (n % 50 == 0) bed.tick(1)
        }
        bed.tick(100)
        val frame = pane.frames.value
        val rows = pane.history(-frame.transcriptRows, 0).map { it.plainText() } + frame.screenText()
        val numbers = rows.mapNotNull { it.trim().toIntOrNull() }
        assertEquals(3, bed.count("pty.attach"))
        assertEquals((1..3000).toList(), numbers)
    }

    @Test
    fun inputWhileReconnectingIsQueuedAndWaitsForTheOwnerToSend() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1")
        val events = bed.collectEvents(a)
        bed.server.serverClose(null)
        bed.tick(1)
        bed.pty.input(a, "ls".utf8(), claim = true)
        bed.pty.input(a, " -l".utf8())
        bed.tick(1)
        assertEquals(5, a.queued)
        assertEquals(listOf("pty.queued", "pty.queued"), events.map { it.stringOf("t") })
        assertEquals(5, (events.last()["bytes"] as JsonPrimitive).intOrNull)
        bed.tick(2_000)
        assertEquals(2, bed.rig.servers.size)
        assertTrue(bed.server.ptyInput.isEmpty())
        assertEquals(5, a.queued)
        assertTrue(bed.pty.sendQueued(a))
        bed.tick(1)
        assertEquals(listOf("ls -l"), bed.inputs())
        assertEquals(listOf(true), bed.server.ptyClaims)
        assertEquals(0, a.queued)
        assertEquals("pty.flushed", events.last().stringOf("t"))
        assertEquals(5, (events.last()["bytes"] as JsonPrimitive).intOrNull)
        assertFalse(bed.pty.sendQueued(a))
        bed.tick(2_000)
        assertEquals(1, bed.server.ptyInput.size)
    }

    @Test
    fun droppingTheQueueSendsNothingAndReportsZero() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1")
        val events = bed.collectEvents(a)
        bed.server.serverClose(null)
        bed.tick(1)
        bed.pty.input(a, "rm -rf build".utf8())
        assertFalse(bed.pty.sendQueued(a))
        bed.pty.dropQueued(a)
        bed.tick(1)
        assertEquals(0, a.queued)
        assertEquals(json("t" to "pty.flushed", "stream" to a.stream, "bytes" to 0), events.last())
        bed.tick(2_000)
        assertFalse(bed.pty.sendQueued(a))
        assertTrue(bed.server.ptyInput.isEmpty())
    }

    @Test
    fun theQueueKeepsAtMostQueueBytesAndDropsTheRest() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1")
        bed.server.serverClose(null)
        bed.tick(1)
        bed.pty.input(a, ByteArray(TerminalLimits.QUEUE_BYTES - 2))
        bed.pty.input(a, ByteArray(10))
        bed.pty.input(a, ByteArray(10))
        assertEquals(TerminalLimits.QUEUE_BYTES, a.queued)
    }

    @Test
    fun aSuspendedAttachmentDropsInputInsteadOfQueueing() = runTest {
        val bed = ptyBed()
        val a = bed.attach("s1")
        bed.pty.suspendAll()
        bed.pty.input(a, byteArrayOf(1))
        assertEquals(0, a.queued)
    }
}

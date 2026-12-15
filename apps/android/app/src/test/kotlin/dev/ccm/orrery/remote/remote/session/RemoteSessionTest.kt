package dev.ccm.orrery.remote.remote.session

import app.cash.turbine.test
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.connection.FakeLink
import dev.ccm.orrery.remote.remote.connection.FakeServer
import dev.ccm.orrery.remote.remote.connection.json
import dev.ccm.orrery.remote.remote.wire.Inbox
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteSessionTest {
    private fun TestScope.open(server: FakeServer, viaRelay: Boolean = false): RemoteSession {
        server.sendBinary("sess1".toByteArray())
        return RemoteSession(server, Inbox(server), FakeLink(), viaRelay, backgroundScope, AppClock { testScheduler.currentTime }).also { it.start() }
    }

    @Test
    fun requestIdsAreBase36AndRepliesMatchById() = runTest {
        val server = FakeServer()
        val session = open(server)
        runCurrent()
        val replies = (1..37).map { n -> async { session.request("noop", json("n" to n)) } }
        runCurrent()
        replies.forEach { it.await() }
        assertEquals("c1", server.commands.first().stringOf("id"))
        assertEquals("c11", server.commands.last().stringOf("id"))
        assertEquals(JsonPrimitive(37), server.commands.last()["n"])
    }

    @Test
    fun oversizedJsonIsRefusedLocally() = runTest {
        val server = FakeServer()
        val session = open(server)
        val error = runCatching { session.request("big", json("x" to "a".repeat(RemoteSession.MAX_JSON_BYTES))) }.exceptionOrNull()
        assertEquals("invalid", (error as RemoteCommandException).code)
        assertEquals("size", error.detail)
        assertTrue(server.commands.isEmpty())
    }

    @Test
    fun closeFailsPendingRequestsAsOffline() = runTest {
        val server = FakeServer(silent = true)
        val session = open(server)
        val call = async { runCatching { session.request("x") } }
        runCurrent()
        server.serverClose(4503)
        runCurrent()
        assertEquals("offline", (call.await().exceptionOrNull() as RemoteCommandException).code)
        assertEquals(4503, session.closed.await())
        assertEquals("offline", (runCatching { session.request("y") }.exceptionOrNull() as RemoteCommandException).code)
    }

    @Test
    fun ptyOutputAndEventsAreDelivered() = runTest {
        val server = FakeServer()
        val session = open(server)
        session.ptyOutput.test {
            session.sendPtyInput(7, "ls".toByteArray())
            runCurrent()
            val chunk = awaitItem()
            assertEquals(7, chunk.stream)
            assertEquals("echo:ls", chunk.bytes.toString(Charsets.UTF_8))
        }
        session.events.test {
            server.pushJson(json("t" to "agent.update", "id" to "a1"))
            assertEquals("agent.update", awaitItem().stringOf("t"))
        }
        session.sendPtyInput(1, ByteArray(0))
        assertTrue(server.ptyInput.size == 1)
    }

    @Test
    fun lanPingMeasuresRoundTrip() = runTest {
        val server = FakeServer()
        val session = open(server)
        var rtt: Long? = null
        session.onRtt = { rtt = it }
        session.sendKeepalive()
        runCurrent()
        assertEquals(0L, rtt)
        assertEquals(1, server.pingFrames)
    }

    @Test
    fun relayKeepaliveIsTextPing() = runTest {
        val server = FakeServer()
        val session = open(server, viaRelay = true)
        val before = session.lastActivityMillis
        advanceTimeBy(5_000)
        session.sendKeepalive()
        runCurrent()
        assertEquals(listOf("ping"), server.texts)
        assertTrue(session.lastActivityMillis > before)
    }

    @Test
    fun undecodableCipherClosesWithHandshakeCode() = runTest {
        val server = FakeServer()
        val session = RemoteSession(server, Inbox(server), object : SecureLink {
            override val closed = false
            override fun seal(kind: Int, stream: Int, payload: ByteArray, claim: Boolean) = listOf(payload)
            override fun open(ciphertext: ByteArray): InboundFrame = throw CryptoException(CryptoFailure.Crypto)
        }, false, backgroundScope, AppClock { 0 })
        server.sendBinary("sess1".toByteArray())
        session.start()
        runCurrent()
        assertEquals(4400, session.closed.await())
        assertTrue(server.closedByClient)
    }
}

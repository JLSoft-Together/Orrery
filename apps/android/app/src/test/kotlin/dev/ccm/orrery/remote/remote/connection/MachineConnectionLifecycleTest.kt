package dev.ccm.orrery.remote.remote.connection

import app.cash.turbine.test
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.session.stringOf
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class MachineConnectionLifecycleTest {
    @Test
    fun networkChangeReconnectsAtOnceLosingTheNetworkWaits() = runTest {
        val network = FakeNetwork()
        val r = rig(network = network, serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        network.channel.send("wifi")
        r.tick()
        assertEquals(1, r.net.calls.size)
        network.channel.send("mobile")
        r.tick(10)
        assertEquals(2, r.net.calls.size)
        assertEquals(LinkStatus.Ready, conn.state.status)
        network.channel.send("none")
        r.tick(10)
        assertEquals(LinkStatus.Reconnecting, conn.state.status)
        assertEquals(LinkReason.NetworkLost, conn.state.reason)
        network.channel.send("wifi")
        r.tick(10)
        assertEquals(LinkStatus.Ready, conn.state.status)
        assertTrue(r.net.calls.size >= 3)
        conn.dispose()
    }

    @Test
    fun backgroundClosesAfterGraceForegroundReconnects() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        conn.goBackground()
        r.tick(29_000)
        assertEquals(LinkStatus.Ready, conn.state.status)
        r.tick(2_000)
        assertEquals(LinkStatus.Idle, conn.state.status)
        assertEquals(LinkReason.Background, conn.state.reason)
        assertTrue(r.servers.first().closedByClient)
        conn.goForeground()
        r.tick()
        assertEquals(LinkStatus.Ready, conn.state.status)
        assertEquals(2, r.servers.size)
        assertEquals(1, r.servers.last().helloCount)
        conn.dispose()
    }

    @Test
    fun foregroundWithinGraceResyncsWithoutReconnecting() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        conn.goBackground()
        r.tick(10_000)
        launch { conn.goForeground() }
        r.tick()
        r.tick(60_000)
        assertEquals(1, r.servers.size)
        assertEquals(listOf("hello", "resync", "ws.get"), r.servers.single().commands.map { it.stringOf("t") })
        assertEquals(LinkStatus.Ready, conn.state.status)
        conn.dispose()
    }

    @Test
    fun requestsTimeOutAfterTenSeconds() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        val call = async { runCatching { conn.session!!.request("silent") } }
        r.tick(9_000)
        assertFalse(call.isCompleted)
        r.tick(2_000)
        val error = call.await().exceptionOrNull()
        assertTrue(error is RemoteCommandException)
        assertEquals("timeout", (error as RemoteCommandException).code)
        conn.dispose()
    }

    @Test
    fun errorRepliesCarryTheContractCode() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        val call = async { runCatching { conn.session!!.request("fail") } }
        r.tick()
        val error = call.await().exceptionOrNull() as RemoteCommandException
        assertEquals("denied", error.code)
        assertEquals("no", error.detail)
        conn.dispose()
    }

    @Test
    fun keepaliveUsesNoisePingFramesOnLan() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        val rtts = mutableListOf<Long>()
        backgroundScope.launch { conn.rtt.collect { rtts += it } }
        conn.connect()
        r.tick()
        r.tick(31_000)
        assertEquals(6, r.servers.single().pingFrames)
        assertTrue(r.servers.single().texts.isEmpty())
        assertEquals(6, rtts.size)
        conn.dispose()
    }

    @Test
    fun keepaliveUsesTextPingOnRelay() = runTest {
        val r = rig(machines = listOf(testMachine(lastHost = null)), serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        r.tick(31_000)
        assertEquals(List(6) { "ping" }, r.servers.single().texts)
        assertEquals(0, r.servers.single().pingFrames)
        conn.dispose()
    }

    @Test
    fun silentPeerIsDeclaredDeadAndReconnected() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        r.servers.single().silent = true
        r.tick(100_000)
        assertTrue(r.servers.size >= 2)
        conn.dispose()
    }

    @Test
    fun frozenPeerGoesOfflineWithinFifteenSeconds() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        r.servers.single().silent = true
        r.tick(14_000)
        assertEquals(LinkStatus.Ready, conn.state.status)
        r.tick(1_100)
        assertEquals(LinkStatus.Reconnecting, conn.state.status)
        assertEquals(LinkReason.NetworkLost, conn.state.reason)
        conn.dispose()
    }

    @Test
    fun busyLinkSendsNoKeepalivePings() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        val server = r.servers.single()
        val before = server.pingFrames
        repeat(12) {
            server.pushPty(1, "x".toByteArray())
            r.tick(3_000)
        }
        assertEquals(before + 1, server.pingFrames)
        assertEquals(LinkStatus.Ready, conn.state.status)
        conn.dispose()
    }

    @Test
    fun retryNowSkipsTheBackoffAndResetsTheAttempts() = runTest {
        val r = rig(machines = listOf(testMachine(lastHost = null)))
        val conn = r.connection()
        conn.connect()
        r.tick(40_000)
        assertEquals(LinkStatus.Reconnecting, conn.state.status)
        val before = r.net.relayCalls.size
        assertTrue(conn.state.attempt >= 4)
        conn.retryNow()
        r.tick(10)
        assertEquals(before + 1, r.net.relayCalls.size)
        assertEquals(1, conn.state.attempt)
        assertEquals(1_000L, conn.state.retryInMillis)
        conn.dispose()
    }

    @Test
    fun retryCountdownCarriesTheSetTime() = runTest {
        val r = rig(machines = listOf(testMachine(lastHost = null)))
        val conn = r.connection()
        conn.connect()
        r.tick(10)
        assertEquals(1_000L, conn.state.retryInMillis)
        assertEquals(r.clock.nowMillis() - 10 + 1_000, conn.state.retryAtMillis())
        conn.dispose()
    }

    @Test
    fun disconnectGoesIdleAndStopsRetrying() = runTest {
        val r = rig(machines = listOf(testMachine(lastHost = null)))
        val conn = r.connection()
        conn.states.test {
            assertEquals(LinkStatus.Idle, awaitItem().status)
            conn.connect()
            assertEquals(LinkStatus.Discovering, awaitItem().status)
            r.tick(10)
            cancelAndIgnoreRemainingEvents()
        }
        conn.disconnect()
        val calls = r.net.relayCalls.size
        r.tick(60_000)
        assertEquals(calls, r.net.relayCalls.size)
        assertEquals(LinkStatus.Idle, conn.state.status)
        assertNull(conn.session)
    }

    @Test
    fun readySessionsEmitsOnEachConnect() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.readySessions.test {
            conn.connect()
            r.tick()
            assertTrue(awaitItem() === conn.session)
            r.servers.last().serverClose(null)
            r.tick(1_100)
            assertTrue(awaitItem() === conn.session)
            cancelAndIgnoreRemainingEvents()
        }
        conn.dispose()
    }
}

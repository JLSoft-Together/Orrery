package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.machines.RelayToken
import dev.ccm.orrery.remote.remote.session.HelloInfo
import dev.ccm.orrery.remote.remote.session.HelloInfoSource
import dev.ccm.orrery.remote.remote.session.stringOf
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.intOrNull
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class MachineConnectionTest {
    @Test
    fun lanFirstGivesReadyOverLanAndSendsHello() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        val seen = mutableListOf<String>()
        backgroundScope.launch { conn.events.collect { seen += it.stringOf("t").orEmpty() } }
        conn.connect()
        r.tick()
        assertEquals(LinkStatus.Ready, conn.state.status)
        assertEquals(LinkRoute.Lan, conn.state.route)
        val hello = r.servers.single().commands.first()
        assertEquals("hello", hello.stringOf("t"))
        assertEquals(1, (hello["proto"] as JsonPrimitive).intOrNull)
        assertEquals("android", hello.stringOf("platform"))
        assertTrue(seen.containsAll(listOf("hello", "snapshot")))
        assertEquals("ws://10.0.0.5:4320/remote", r.net.lanCalls.single().url)
        conn.dispose()
    }

    @Test
    fun eventCarryingReIsStillAnEvent() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        val seen = mutableListOf<JsonObject>()
        backgroundScope.launch { conn.events.collect { seen += it } }
        conn.connect()
        r.tick()
        r.servers.single().pushJson(json("t" to "confirm.ask", "cid" to "cid1", "re" to "c9", "title" to "Close?"))
        r.tick()
        assertEquals(1, seen.count { it.stringOf("t") == "confirm.ask" })
        conn.dispose()
    }

    @Test
    fun relayIsUsedAfterTheLanBudget() = runTest {
        val r = rig(discovery = FakeDiscovery(), serverFactory = ::plain)
        r.net.lan = { throw IllegalStateException("down") }
        val started = r.clock.nowMillis()
        val conn = r.connection()
        conn.connect()
        r.tick(1_400)
        assertTrue(r.net.relayCalls.isEmpty())
        assertEquals(LinkStatus.Discovering, conn.state.status)
        r.tick(200)
        assertEquals(1, r.net.relayCalls.size)
        assertEquals(1_500L, r.net.relayCalls.single().at - started)
        assertEquals("wss://relay.example/p/m1?t=tok-m1", r.net.relayCalls.single().url)
        assertEquals(LinkStatus.Ready, conn.state.status)
        assertEquals(LinkRoute.Relay, conn.state.route)
        conn.dispose()
    }

    @Test
    fun mdnsEndpointIsUsedWhenNoLanAddressIsRemembered() = runTest {
        val r = rig(
            machines = listOf(testMachine(lastHost = null, lastPort = null)),
            discovery = FakeDiscovery(LanEndpoint("192.168.1.9", 4333), 200),
            serverFactory = ::plain,
        )
        val conn = r.connection()
        conn.connect()
        r.tick(300)
        assertEquals(LinkRoute.Lan, conn.state.route)
        assertEquals("ws://192.168.1.9:4333/remote", r.net.lanCalls.single().url)
        val saved = r.machines.get("m1")!!
        assertEquals("192.168.1.9", saved.lastHost)
        assertEquals(4333, saved.lastPort)
        conn.dispose()
    }

    @Test
    fun backoffDoublesThenStaysAtThirtySeconds() = runTest {
        val r = rig(machines = listOf(testMachine(lastHost = null)))
        val conn = r.connection()
        conn.connect()
        r.tick(5 * 60_000)
        val calls = r.net.relayCalls
        val gaps = (1 until calls.size).map { (calls[it].at - calls[it - 1].at) / 1000 }
        assertEquals(listOf(1L, 2, 4, 8, 16, 30, 30, 30), gaps.take(8))
        assertEquals(LinkStatus.Reconnecting, conn.state.status)
        assertEquals(30_000L, conn.state.retryInMillis)
        conn.dispose()
    }

    @Test
    fun successfulConnectionResetsTheBackoff() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        val readyAt = mutableListOf<Long>()
        val droppedAt = mutableListOf<Long>()
        conn.onTransition = { s ->
            if (s.status == LinkStatus.Ready) readyAt += r.clock.nowMillis()
            if (s.status == LinkStatus.Reconnecting && s.retryInMillis == null) droppedAt += r.clock.nowMillis()
        }
        conn.connect()
        r.tick()
        r.servers.last().serverClose(null)
        r.tick(2_000)
        r.servers.last().serverClose(null)
        r.tick(2_000)
        assertEquals(3, readyAt.size)
        assertEquals(2, droppedAt.size)
        assertEquals(1L, (readyAt[1] - droppedAt[0]) / 1000)
        assertEquals(1L, (readyAt[2] - droppedAt[1]) / 1000)
        conn.dispose()
    }

    @Test
    fun close4401OnLanHandshakeMarksRevokedAndStops() = runTest {
        val r = rig(serverFactory = { FakeServer(closeOnHandshake = 4401) })
        val conn = r.connection()
        conn.connect()
        r.tick(120_000)
        assertEquals(LinkStatus.Revoked, conn.state.status)
        assertTrue(r.machines.get("m1")!!.revoked)
        assertEquals(1, r.net.calls.size)
        conn.dispose()
    }

    @Test
    fun close4426GivesProtoTooOldAndNoRetry() = runTest {
        val r = rig(serverFactory = { FakeServer(closeOnHandshake = 4426) })
        val conn = r.connection()
        conn.connect()
        r.tick(120_000)
        assertEquals(LinkStatus.ProtoTooOld, conn.state.status)
        assertEquals(1, conn.state.minProto)
        assertEquals(1, r.net.calls.size)
        conn.dispose()
    }

    @Test
    fun relayClose4503MeansDesktopAbsentAndKeepsRetrying() = runTest {
        val r = rig(machines = listOf(testMachine(lastHost = null)), serverFactory = { FakeServer(closeOnHandshake = 4503) })
        val conn = r.connection()
        conn.connect()
        r.tick(100)
        assertEquals(LinkStatus.Reconnecting, conn.state.status)
        assertEquals(LinkReason.DesktopAbsent, conn.state.reason)
        r.tick(4_000)
        assertTrue(r.net.relayCalls.size >= 3)
        conn.dispose()
    }

    @Test
    fun relayClose4429BacksOffAtTheMaximumDelay() = runTest {
        val r = rig(machines = listOf(testMachine(lastHost = null)), serverFactory = { FakeServer(closeOnHandshake = 4429) })
        val conn = r.connection()
        conn.connect()
        r.tick(29_000)
        assertEquals(1, r.net.relayCalls.size)
        assertEquals(LinkReason.RateLimited, conn.state.reason)
        r.tick(2_000)
        assertEquals(2, r.net.relayCalls.size)
        conn.dispose()
    }

    @Test
    fun expiredRelayTokenNeverTouchesTheRelay() = runTest {
        val r = rig(machines = listOf(testMachine(lastHost = null, token = RelayToken("old", 1))), serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick(20_000)
        assertTrue(r.net.relayCalls.isEmpty())
        assertEquals(LinkStatus.Offline, conn.state.status)
        assertEquals(LinkReason.TokenExpired, conn.state.reason)
        conn.dispose()
    }

    @Test
    fun handshakeThatNeverAnswersTimesOutAndRetries() = runTest {
        val r = rig(serverFactory = { FakeServer(answerHandshake = false) })
        val conn = r.connection()
        conn.connect()
        r.tick(4_000)
        assertEquals(LinkStatus.Handshaking, conn.state.status)
        r.tick(2_000)
        assertTrue(r.servers.first().closedByClient)
        assertEquals(4400, r.servers.first().closeCode)
        assertFalse(conn.state.status == LinkStatus.Ready)
        assertEquals(LinkReason.HandshakeFailed, conn.state.reason)
        r.tick(3_000)
        assertTrue(r.net.lanCalls.size >= 2)
        conn.dispose()
    }

    @Test
    fun droppingMidHandshakeReconnectsWithoutRevoking() = runTest {
        var first = true
        val r = rig(serverFactory = { FakeServer(dropOnHandshake = first).also { first = false } })
        val conn = r.connection()
        conn.connect()
        r.tick(3_000)
        assertEquals(LinkStatus.Ready, conn.state.status)
        assertFalse(r.machines.get("m1")!!.revoked)
        conn.dispose()
    }

    @Test
    fun deviceRevokedEventStopsForGood() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        r.servers.single().pushJson(json("t" to "device.revoked"))
        r.tick(120_000)
        assertEquals(LinkStatus.Revoked, conn.state.status)
        assertTrue(r.machines.get("m1")!!.revoked)
        assertEquals(1, r.net.calls.size)
        conn.dispose()
    }

    @Test
    fun helloReplyRefreshesTheStoredRelayToken() = runTest {
        val r = rig(serverFactory = { FakeServer(relayToken = makeTokenText(4_100_000_000)) })
        val conn = r.connection()
        conn.connect()
        r.tick()
        assertEquals(4_100_000_000L, r.machines.get("m1")!!.relayToken!!.exp)
        conn.dispose()
    }

    @Test
    fun twoMachinesConnectIndependently() = runTest {
        val r = rig(
            machines = listOf(testMachine(id = "m1", lastHost = "10.0.0.5"), testMachine(id = "m2", lastHost = "10.0.0.6")),
            serverFactory = ::plain,
        )
        val a = r.connection("m1")
        val b = r.connection("m2")
        a.connect()
        b.connect()
        r.tick()
        assertEquals(LinkStatus.Ready, a.state.status)
        assertEquals(LinkStatus.Ready, b.state.status)
        assertEquals(2, r.servers.size)
        r.servers.first().serverClose(null)
        r.tick(10)
        assertEquals(LinkStatus.Reconnecting, a.state.status)
        assertEquals(LinkStatus.Ready, b.state.status)
        a.dispose()
        b.dispose()
    }

    @Test
    fun helloCarriesDeviceInfoAndCaps() = runTest {
        val info = HelloInfo(appVersion = "4.0.10", appBuild = "3", model = "Samsung SM-A336B", os = "Android 14")
        val r = rig(serverFactory = ::plain, helloInfo = HelloInfoSource { info })
        val conn = r.connection()
        conn.connect()
        r.tick()
        val hello = r.servers.single().commands.first()
        assertEquals("4.0.10", hello.stringOf("appVersion"))
        assertEquals("3", hello.stringOf("appBuild"))
        assertEquals("Samsung SM-A336B", hello.stringOf("model"))
        assertEquals("Android 14", hello.stringOf("os"))
        assertEquals(JsonArray(listOf(JsonPrimitive("chat"), JsonPrimitive("clip"))), hello["caps"])
        conn.dispose()
    }

    @Test
    fun helloWithoutDeviceInfoOmitsTheFields() = runTest {
        val r = rig(serverFactory = ::plain)
        val conn = r.connection()
        conn.connect()
        r.tick()
        assertEquals(LinkStatus.Ready, conn.state.status)
        val hello = r.servers.single().commands.first()
        for (key in listOf("appVersion", "appBuild", "model", "os")) assertFalse(key, hello.containsKey(key))
        conn.dispose()
    }
}

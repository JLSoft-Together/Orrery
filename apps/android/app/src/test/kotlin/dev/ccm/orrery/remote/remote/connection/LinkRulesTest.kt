package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.remote.discovery.DiscoveryRules
import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class LinkRulesTest {
    private val config = ConnectionConfig()

    @Test
    fun delayForMapsFailuresToTheDocumentedSequence() {
        assertEquals(listOf(1L, 2, 4, 8, 16, 30, 30, 30), (1..8).map { config.delayFor(it) / 1000 })
        assertEquals(1_000L, config.delayFor(0))
    }

    @Test
    fun beatFollowsSilenceWithTheFakeClock() {
        val last = 1_000_000L
        fun at(ms: Long) = LinkRules.beat(last + ms, last, config)
        assertEquals(LinkRules.Beat.Quiet, at(0))
        assertEquals(LinkRules.Beat.Quiet, at(3_999))
        assertEquals(LinkRules.Beat.Ping, at(4_000))
        assertEquals(LinkRules.Beat.Ping, at(10_000))
        assertEquals(LinkRules.Beat.Dead, at(10_001))
    }

    @Test
    fun worstCaseOfflineDelayStaysUnderFifteenSeconds() {
        assertEquals(5_000L, config.keepaliveMillis)
        assertTrue(config.deadAfterMillis + config.keepaliveMillis <= 15_000)
    }

    @Test
    fun retryDelaySkipsAndCapsRateLimits() {
        assertEquals(0L, LinkRules.retryDelay(config, 3, LinkReason.RateLimited, skip = true))
        assertEquals(30_000L, LinkRules.retryDelay(config, 1, LinkReason.RateLimited, skip = false))
        assertEquals(4_000L, LinkRules.retryDelay(config, 3, LinkReason.NetworkLost, skip = false))
    }

    @Test
    fun closeCodesMapToStates() {
        val revoked = LinkRules.classifyClose(4401, viaRelay = true, hint = LinkReason.None, proto = 1)
        assertEquals(LinkStatus.Revoked, revoked.status)
        assertEquals(LinkRoute.Relay, revoked.route)
        val old = LinkRules.classifyClose(4426, viaRelay = false, hint = LinkReason.None, proto = 1)
        assertEquals(LinkStatus.ProtoTooOld, old.status)
        assertEquals(1, old.minProto)
        assertEquals(LinkReason.DesktopAbsent, LinkRules.classifyClose(4503, true, LinkReason.None, 1).reason)
        assertEquals(LinkReason.RemoteOff, LinkRules.classifyClose(4503, true, LinkReason.RemoteOff, 1).reason)
        assertEquals(LinkReason.RateLimited, LinkRules.classifyClose(4429, true, LinkReason.Restarting, 1).reason)
        assertEquals(LinkReason.HandshakeFailed, LinkRules.classifyClose(null, false, LinkReason.None, 1).reason)
        assertEquals(LinkReason.NetworkLost, LinkRules.classifyClose(1006, false, LinkReason.NetworkLost, 1).reason)
    }

    @Test
    fun helloFailureMapsProto() {
        assertEquals(LinkStatus.ProtoTooOld, LinkRules.helloFailure("proto", LinkRoute.Lan, 1).status)
        assertEquals(LinkReason.HandshakeFailed, LinkRules.helloFailure("internal", LinkRoute.Lan, 1).reason)
    }

    @Test
    fun eventHints() {
        assertEquals(LinkReason.RemoteOff, LinkRules.hintFor("remote.off"))
        assertEquals(LinkReason.Restarting, LinkRules.hintFor("machine.restarting"))
        assertNull(LinkRules.hintFor("snapshot"))
    }

    @Test
    fun relayUrlsMatchTheDartEncoding() {
        assertEquals("wss://relay.example/p/m1?t=tok", RelayUrls.phone("https://relay.example/", "m1", "tok"))
        assertEquals("ws://host:8/p/a%20b?pt=x+y%2Fz", RelayUrls.pair(" http://host:8// ", "a b", "x y/z"))
        assertEquals("wss://r/p/a~(b)*?t=a%2Ab~%21", RelayUrls.phone("wss://r", "a~(b)*", "a*b~!"))
        assertEquals("ws://10.0.0.5:4320/remote", RelayUrls.lan("10.0.0.5", 4320))
        assertEquals("ws://[fe80::1]:4320/remote", RelayUrls.lan("fe80::1", 4320))
    }

    @Test
    fun discoveryRulesPickMachineAndIpv4() {
        assertEquals("m1", DiscoveryRules.machineOf(mapOf("machine" to "", "machineId" to "m1", "id" to "x")))
        assertNull(DiscoveryRules.machineOf(mapOf("other" to "m1")))
        assertEquals("10.0.0.2", DiscoveryRules.pickHost(listOf("fe80::1", "10.0.0.2")))
        assertNull(DiscoveryRules.pickHost(listOf("fe80::1")))
    }

    @Test
    fun routeUpdateOnlyWhenSomethingChanged() {
        val machine = testMachine()
        val same = Opened(FakeServer(), LinkRoute.Lan, LanEndpoint("10.0.0.5", 4320))
        assertNull(MachineUpdates.routeUpdate(machine, same, json("name" to "Studio")))
        val moved = Opened(FakeServer(), LinkRoute.Lan, LanEndpoint("10.0.0.9", 4321))
        val updated = MachineUpdates.routeUpdate(machine, moved, json("name" to "Desk", "relayToken" to makeTokenText(5)))!!
        assertEquals("10.0.0.9", updated.lastHost)
        assertEquals(4321, updated.lastPort)
        assertEquals("Desk", updated.name)
        assertEquals(5L, updated.relayToken!!.exp)
        assertNull(MachineUpdates.routeUpdate(machine, Opened(FakeServer(), LinkRoute.Relay, null), json("relayToken" to "!")))
    }
}

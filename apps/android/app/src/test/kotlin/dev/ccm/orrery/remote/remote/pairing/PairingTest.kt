package dev.ccm.orrery.remote.remote.pairing

import dev.ccm.orrery.remote.remote.connection.FakeDiscovery
import dev.ccm.orrery.remote.remote.connection.makeTokenText
import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.machines.KeyStore
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PairingTest {
    private fun qr(host: String? = "192.168.1.20", exp: Long = 4_000_000_000, relay: String? = "https://relay.example") =
        FakePairCrypto.qrText(host = host, port = if (host == null) null else 4320, relay = relay, exp = exp)

    private fun v2(lan: List<String> = listOf("192.168.1.20:4320"), pt: String? = null) =
        FakePairCrypto.qrText(relay = "https://relay.example", lan = lan, pt = pt)

    private val ok = verdictOf("t" to "pair.ok", "name" to "Studio PC")

    @Test
    fun successfulPairingStoresTheMachineRouteAndRelayToken() = runBlocking {
        val token = makeTokenText(4_200_000_000)
        val rig = PairRig({ FakePairServer(verdict = verdictOf("t" to "pair.ok", "name" to "Studio PC", "relay" to "https://relay.example/", "relayToken" to token)) })
        val machine = rig.pair(qr())
        assertEquals("machine-x", machine.id)
        assertEquals("Studio PC", machine.name)
        assertEquals("192.168.1.20", machine.lastHost)
        assertEquals(4320, machine.lastPort)
        assertEquals("https://relay.example/", machine.relayUrl)
        assertEquals(4_200_000_000, machine.relayToken!!.exp)
        assertEquals(listOf("ws://192.168.1.20:4320/remote"), rig.sockets)
        assertNotNull(rig.repo.get("machine-x"))
        assertEquals(token, rig.kv.read(MachineRepository.tokenKey("machine-x")))
        assertNotNull(rig.kv.read(KeyStore.KEY_NAME))
    }

    @Test
    fun tokenInMapFormAndMissingTokenAreBothAccepted() = runBlocking {
        val mapped = buildJsonObject { put("token", JsonPrimitive(makeTokenText(4_300_000_000))) }
        val rig = PairRig({ FakePairServer(verdict = verdictOf("t" to "pair.ok", "relayToken" to mapped)) })
        val machine = rig.pair(qr())
        assertEquals("Studio", machine.name)
        assertEquals(4_300_000_000, machine.relayToken!!.exp)
        val bare = PairRig({ FakePairServer(verdict = verdictOf("t" to "pair.ok")) })
        val second = bare.pair(qr())
        assertNull(second.relayToken)
        assertEquals("https://relay.example", second.relayUrl)
    }

    @Test
    fun desktopKeyDifferentFromTheQrStopsBeforeMsg3() = runBlocking {
        lateinit var server: FakePairServer
        val rig = PairRig({ FakePairServer(msg2 = "pair2:mismatch").also { server = it } })
        assertEquals(PairFailure.KeyMismatch, failureOf { rig.pair(qr()) })
        assertEquals(listOf("pair1"), server.received)
        assertTrue(server.closedByClient)
        assertTrue(rig.repo.all.isEmpty())
    }

    @Test
    fun expiredOrMalformedQrNeverOpensASocket() = runBlocking {
        val rig = PairRig({ FakePairServer() })
        assertEquals(PairFailure.Expired, failureOf { rig.pair(qr(exp = 5)) })
        assertEquals(PairFailure.BadQr, failureOf { rig.pair("garbage") })
        assertTrue(rig.sockets.isEmpty())
    }

    @Test
    fun desktopRefusingGivesDeniedAndStoresNothing() = runBlocking {
        val rig = PairRig({ FakePairServer(verdict = verdictOf("t" to "pair.denied")) })
        assertEquals(PairFailure.Denied, failureOf { rig.pair(qr()) })
        assertTrue(rig.repo.all.isEmpty())
    }

    @Test
    fun connectionLostDuringTheHandshakeIsANetworkFailure() = runBlocking {
        val rig = PairRig({ FakePairServer(dropAfterMsg3 = true) })
        assertEquals(PairFailure.Network, failureOf { rig.pair(qr()) })
        val refused = PairRig({ refuse() })
        assertEquals(PairFailure.Network, failureOf { refused.pair(qr()) })
        assertTrue(refused.repo.all.isEmpty())
    }

    @Test
    fun noAnswerFromTheDesktopConfirmDialogTimesOut() = runBlocking {
        val rig = PairRig({ FakePairServer(verdict = null) })
        assertEquals(PairFailure.Timeout, failureOf { rig.pair(qr()) })
    }

    @Test
    fun qrWithoutHostFallsBackToMdnsNoneFoundMeansNoRoute() = runBlocking {
        val found = PairRig({ FakePairServer() }, discovery = FakeDiscovery(LanEndpoint("10.1.1.1", 4400)))
        found.pair(qr(host = null))
        assertEquals(listOf("ws://10.1.1.1:4400/remote"), found.sockets)
        val none = PairRig({ FakePairServer() }, discovery = FakeDiscovery())
        assertEquals(PairFailure.NoRoute, failureOf { none.pair(qr(host = null)) })
    }

    @Test
    fun deviceKeyAndIdAreCreatedOnceAndReused() = runBlocking {
        val rig = PairRig({ FakePairServer() })
        rig.pair(qr())
        val first = rig.pairing.keys.load()
        val again = KeyStore(rig.kv, { ByteArray(32) }).load()
        assertEquals(first.deviceId, again.deviceId)
        assertTrue(first.privateKey.contentEquals(again.privateKey))
        assertTrue(again.deviceId.length > 10)
    }

    @Test
    fun theFirstLanRouteThatAnswersWinsAndIsRemembered() = runBlocking {
        val rig = PairRig({ url -> if (url.contains("10.0.0.9")) FakePairServer(verdict = ok) else refuse() }, pairLanBudgetMillis = 60)
        val machine = rig.pair(v2(lan = listOf("192.168.1.20:4320", "10.0.0.9:4400"), pt = TICKET))
        assertEquals(setOf("ws://192.168.1.20:4320/remote", "ws://10.0.0.9:4400/remote"), rig.sockets.toSet())
        assertEquals("10.0.0.9" to 4400, machine.lastHost to machine.lastPort)
        assertEquals(listOf(LinkRoute.Lan), rig.routes)
    }

    @Test
    fun noLanAnswerPairsThroughTheRelayWithTheTicket() = runBlocking {
        val rig = PairRig({ url -> if (url.startsWith("wss")) FakePairServer(verdict = ok) else refuse() }, pairLanBudgetMillis = 60)
        val machine = rig.pair(v2(pt = TICKET))
        assertEquals("wss://relay.example/p/machine-x?pt=$TICKET", rig.sockets.last())
        assertEquals(listOf(LinkRoute.Lan, LinkRoute.Relay), rig.routes)
        assertEquals("192.168.1.20" to 4320, machine.lastHost to machine.lastPort)
        assertEquals("https://relay.example", machine.relayUrl)
        assertNotNull(rig.repo.get("machine-x"))
    }

    @Test
    fun aLanSocketThatNeverOpensInTimeFallsBackToTheRelay() = runBlocking {
        val hang = CompletableDeferred<FakePairServer>()
        val rig = PairRig({ url -> if (url.startsWith("wss")) FakePairServer(verdict = ok) else hang.await() }, pairLanBudgetMillis = 60)
        val started = System.currentTimeMillis()
        rig.pair(v2(pt = TICKET))
        assertTrue(System.currentTimeMillis() - started < 2_000)
        assertEquals(listOf(LinkRoute.Lan, LinkRoute.Relay), rig.routes)
    }

    @Test
    fun lanFailureBeforeMsg3FallsBackAfterMsg3ItDoesNot() = runBlocking {
        val mismatch = PairRig({ url -> if (url.startsWith("wss")) FakePairServer(verdict = ok) else FakePairServer(msg2 = "pair2:mismatch") }, pairLanBudgetMillis = 60)
        mismatch.pair(v2(pt = TICKET))
        assertEquals(listOf(LinkRoute.Lan, LinkRoute.Relay), mismatch.routes)
        val late = PairRig({ url -> if (url.startsWith("wss")) FakePairServer(verdict = ok) else FakePairServer(dropAfterMsg3 = true) }, pairLanBudgetMillis = 60)
        assertEquals(PairFailure.Network, failureOf { late.pair(v2(pt = TICKET)) })
        assertEquals(listOf(LinkRoute.Lan), late.routes)
        assertTrue(late.sockets.none { it.startsWith("wss") })
    }

    @Test
    fun withoutATicketThereIsNoRelayTryARefusedRelayIsNetwork() = runBlocking {
        val noTicket = PairRig({ refuse() }, pairLanBudgetMillis = 60)
        assertEquals(PairFailure.Network, failureOf { noTicket.pair(v2()) })
        assertEquals(listOf("ws://192.168.1.20:4320/remote"), noTicket.sockets)
        val noLan = PairRig({ refuse() }, pairLanBudgetMillis = 60)
        assertEquals(PairFailure.NoRoute, failureOf { noLan.pair(v2(lan = emptyList())) })
        val relayDown = PairRig({ refuse() }, pairLanBudgetMillis = 60)
        assertEquals(PairFailure.Network, failureOf { relayDown.pair(v2(pt = TICKET)) })
        assertEquals(listOf(LinkRoute.Lan, LinkRoute.Relay), relayDown.routes)
    }

    @Test
    fun aDeniedRelayPairingStoresNothing() = runBlocking {
        val rig = PairRig({ url -> if (url.startsWith("wss")) FakePairServer(verdict = verdictOf("t" to "pair.denied")) else refuse() }, pairLanBudgetMillis = 60)
        assertEquals(PairFailure.Denied, failureOf { rig.pair(v2(pt = TICKET)) })
        assertTrue(rig.repo.all.isEmpty())
    }

    private companion object {
        const val TICKET = "ticket-0001-AAAAAAAAAA"
    }
}

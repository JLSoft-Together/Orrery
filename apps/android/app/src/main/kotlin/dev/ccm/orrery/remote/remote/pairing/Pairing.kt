package dev.ccm.orrery.remote.remote.pairing

import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.connection.ConnectionConfig
import dev.ccm.orrery.remote.remote.connection.RelayUrls
import dev.ccm.orrery.remote.remote.discovery.LanDiscovery
import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import dev.ccm.orrery.remote.remote.discovery.NoDiscovery
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.machines.KeyStore
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.machines.PhoneIdentity
import dev.ccm.orrery.remote.remote.machines.RelayToken
import dev.ccm.orrery.remote.remote.session.CryptoException
import dev.ccm.orrery.remote.remote.session.CryptoFailure
import dev.ccm.orrery.remote.remote.session.SecureLink
import dev.ccm.orrery.remote.remote.session.WireJson
import dev.ccm.orrery.remote.remote.session.stringOf
import dev.ccm.orrery.remote.remote.wire.FrameKind
import dev.ccm.orrery.remote.remote.wire.Inbox
import dev.ccm.orrery.remote.remote.wire.InboxTimeoutException
import dev.ccm.orrery.remote.remote.wire.SocketClosedException
import dev.ccm.orrery.remote.remote.wire.WireConnector
import dev.ccm.orrery.remote.remote.wire.WireSocket
import java.security.MessageDigest
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

enum class PairFailure { BadQr, Expired, NoRoute, Network, KeyMismatch, Timeout, Denied, Protocol }

class PairException(val failure: PairFailure) : Exception("pair $failure")

private class EarlyFailure(val failure: PairFailure) : Exception("early $failure")

private class VerdictTimeout : Exception("pair confirm")

typealias PairRouteListener = (LinkRoute) -> Unit

class Pairing(
    private val crypto: PairCrypto,
    private val connector: WireConnector,
    val keys: KeyStore,
    private val machines: MachineRepository,
    private val deviceName: String,
    private val clock: AppClock,
    private val discovery: LanDiscovery = NoDiscovery,
    private val config: ConnectionConfig = ConnectionConfig(),
    private val confirmTimeoutMillis: Long = CONFIRM_TIMEOUT_MILLIS,
) {
    suspend fun pair(qrText: String, onRoute: PairRouteListener? = null): Machine {
        val text = qrText.trim()
        val qr = try {
            crypto.decodeQr(text)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            throw PairException(PairFailure.BadQr)
        }
        if (nowSeconds() >= qr.exp) throw PairException(PairFailure.Expired)
        val identity = keys.load()
        val first = start(text, identity)
        val candidates = candidatesOf(qr)
        val relay = qr.relay
        val ticket = qr.ticket
        val canRelay = !relay.isNullOrEmpty() && ticket != null
        onRoute?.invoke(LinkRoute.Lan)
        val opened = openPairLan(connector, candidates, discovery, qr.machine, config.pairLanBudgetMillis)
        if (opened != null) {
            try {
                return attempt(opened.socket, first, qr, opened.endpoint)
            } catch (early: EarlyFailure) {
                if (!canRelay) throw PairException(early.failure)
            }
        } else if (!canRelay) {
            throw PairException(if (candidates.isEmpty()) PairFailure.NoRoute else PairFailure.Network)
        }
        onRoute?.invoke(LinkRoute.Relay)
        val socket = try {
            connector.connect(RelayUrls.pair(relay!!, qr.machine, ticket!!), config.relayConnectTimeoutMillis)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            throw PairException(PairFailure.Network)
        }
        val again = if (opened == null) first else start(text, identity)
        try {
            return attempt(socket, again, qr, null)
        } catch (early: EarlyFailure) {
            throw PairException(early.failure)
        }
    }

    private fun nowSeconds(): Long = clock.nowMillis() / 1000

    private fun candidatesOf(qr: QrData): List<LanEndpoint> {
        if (qr.lan.isNotEmpty()) return qr.lan
        val host = qr.host
        if (host.isNullOrEmpty()) return emptyList()
        return listOf(LanEndpoint(host, qr.port ?: config.lanPort))
    }

    private fun start(text: String, identity: PhoneIdentity): PairHandshake = try {
        crypto.pairStart(identity.privateKey, text, identity.deviceId, deviceName, nowSeconds())
    } catch (error: CryptoException) {
        throw PairException(if (error.failure == CryptoFailure.Expired) PairFailure.Expired else PairFailure.BadQr)
    }

    private suspend fun attempt(socket: WireSocket, handshake: PairHandshake, qr: QrData, endpoint: LanEndpoint?): Machine {
        try {
            val inbox = Inbox(socket)
            val result = exchange(socket, inbox, handshake, qr)
            val reply = verdict(inbox, result.link)
            if (reply.stringOf("t") == "pair.denied") throw PairException(PairFailure.Denied)
            val machine = machineFrom(reply, qr, endpoint)
            machines.save(machine)
            return machine
        } finally {
            socket.close()
        }
    }

    private suspend fun exchange(socket: WireSocket, inbox: Inbox, handshake: PairHandshake, qr: QrData): PairResult {
        val result = try {
            socket.sendBinary(handshake.msg1)
            handshake.finish(inbox.nextBinary(config.handshakeTimeoutMillis))
        } catch (error: InboxTimeoutException) {
            throw EarlyFailure(PairFailure.Timeout)
        } catch (error: SocketClosedException) {
            throw EarlyFailure(PairFailure.Network)
        } catch (error: CryptoException) {
            throw EarlyFailure(if (error.failure == CryptoFailure.KeyMismatch) PairFailure.KeyMismatch else PairFailure.Protocol)
        }
        if (!MessageDigest.isEqual(result.desktopKey, qr.mkey) || result.machineId != qr.machine) {
            throw EarlyFailure(PairFailure.KeyMismatch)
        }
        socket.sendBinary(result.msg3)
        return result
    }

    private suspend fun verdict(inbox: Inbox, link: SecureLink): JsonObject = try {
        awaitVerdict(inbox, link)
    } catch (error: InboxTimeoutException) {
        throw PairException(PairFailure.Timeout)
    } catch (error: VerdictTimeout) {
        throw PairException(PairFailure.Timeout)
    } catch (error: SocketClosedException) {
        throw PairException(PairFailure.Network)
    } catch (error: CryptoException) {
        throw PairException(PairFailure.Protocol)
    }

    private suspend fun awaitVerdict(inbox: Inbox, link: SecureLink): JsonObject {
        val deadline = clock.nowMillis() + confirmTimeoutMillis
        while (true) {
            val left = deadline - clock.nowMillis()
            if (left <= 0) throw VerdictTimeout()
            val frame = link.open(inbox.nextBinary(left)) ?: continue
            if (frame.kind != FrameKind.JSON) continue
            val decoded = WireJson.decodeObject(frame.payload) ?: continue
            val type = decoded.stringOf("t")
            if (type == "pair.ok" || type == "pair.denied") return decoded
        }
    }

    private fun machineFrom(reply: JsonObject, qr: QrData, endpoint: LanEndpoint?): Machine {
        val name = reply.stringOf("name")
        val relay = reply.stringOf("relay")
        val tokenText = when (val field = reply["relayToken"]) {
            is JsonPrimitive -> field.takeIf { it.isString }?.content
            is JsonObject -> field.stringOf("token")
            else -> null
        }
        val lan = endpoint ?: candidatesOf(qr).firstOrNull()
        return Machine(
            id = qr.machine,
            name = if (!name.isNullOrEmpty()) name else qr.name,
            mkey = qr.mkey,
            pairedAt = nowSeconds(),
            lastHost = lan?.host,
            lastPort = lan?.port,
            relayUrl = if (!relay.isNullOrEmpty()) relay else qr.relay,
            relayToken = tokenText?.let { RelayToken.parse(it) },
        )
    }

    companion object {
        const val CONFIRM_TIMEOUT_MILLIS = 90_000L
    }
}

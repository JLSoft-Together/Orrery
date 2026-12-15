package dev.ccm.orrery.remote.remote.session

import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.machines.PhoneIdentity
import dev.ccm.orrery.remote.remote.wire.CloseCode
import dev.ccm.orrery.remote.remote.wire.Inbox
import dev.ccm.orrery.remote.remote.wire.InboxTimeoutException
import dev.ccm.orrery.remote.remote.wire.SocketClosedException
import dev.ccm.orrery.remote.remote.wire.WireSocket

class HandshakeOutcome private constructor(val link: SecureLink?, val inbox: Inbox?, val failure: LinkState?) {
    companion object {
        fun ok(link: SecureLink, inbox: Inbox) = HandshakeOutcome(link, inbox, null)

        fun failed(failure: LinkState) = HandshakeOutcome(null, null, failure)
    }
}

class SessionHandshakeInput(
    val socket: WireSocket,
    val route: LinkRoute,
    val machine: Machine,
    val identity: PhoneIdentity,
)

suspend fun runSessionHandshake(
    input: SessionHandshakeInput,
    crypto: SessionCrypto,
    machines: MachineRepository,
    timeoutMillis: Long,
    classify: (code: Int?, viaRelay: Boolean) -> LinkState,
): HandshakeOutcome {
    val socket = input.socket
    val inbox = Inbox(socket)
    val reconnecting = LinkState(status = LinkStatus.Reconnecting, route = input.route, reason = LinkReason.HandshakeFailed)
    return try {
        val handshake = crypto.sessionStart(input.identity.privateKey, input.machine.mkey, input.identity.deviceId)
        socket.sendBinary(handshake.msg1)
        val msg2 = inbox.nextBinary(timeoutMillis)
        HandshakeOutcome.ok(handshake.finish(msg2), inbox)
    } catch (error: SocketClosedException) {
        val next = classify(error.code, input.route == LinkRoute.Relay)
        if (error.code == CloseCode.REVOKED && input.route == LinkRoute.Lan) {
            machines.save(input.machine.copy(revoked = true))
        }
        HandshakeOutcome.failed(next)
    } catch (error: InboxTimeoutException) {
        socket.close(CloseCode.HANDSHAKE)
        HandshakeOutcome.failed(reconnecting)
    } catch (error: CryptoException) {
        socket.close(CloseCode.HANDSHAKE)
        if (error.failure == CryptoFailure.ProtoTooOld) {
            HandshakeOutcome.failed(LinkState(status = LinkStatus.ProtoTooOld, route = input.route, minProto = error.value))
        } else {
            HandshakeOutcome.failed(reconnecting)
        }
    }
}

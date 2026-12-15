package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.wire.CloseCode

object LinkRules {
    fun classifyClose(code: Int?, viaRelay: Boolean, hint: LinkReason, proto: Int): LinkState {
        val route = if (viaRelay) LinkRoute.Relay else LinkRoute.Lan
        return when (code) {
            CloseCode.REVOKED -> LinkState(status = LinkStatus.Revoked, route = route)
            CloseCode.PROTO_TOO_OLD -> LinkState(status = LinkStatus.ProtoTooOld, route = route, minProto = proto)
            CloseCode.GATEWAY_DOWN -> LinkState(
                status = LinkStatus.Reconnecting,
                route = route,
                reason = if (hint == LinkReason.None) LinkReason.DesktopAbsent else hint,
            )
            CloseCode.RATE -> LinkState(status = LinkStatus.Reconnecting, route = route, reason = LinkReason.RateLimited)
            else -> LinkState(
                status = LinkStatus.Reconnecting,
                route = route,
                reason = if (hint == LinkReason.None) LinkReason.HandshakeFailed else hint,
            )
        }
    }

    fun helloFailure(code: String, route: LinkRoute, proto: Int): LinkState =
        if (code == "proto") {
            LinkState(status = LinkStatus.ProtoTooOld, route = route, minProto = proto)
        } else {
            LinkState(status = LinkStatus.Reconnecting, route = route, reason = LinkReason.HandshakeFailed)
        }

    fun retryDelay(config: ConnectionConfig, failures: Int, reason: LinkReason, skip: Boolean): Long = when {
        skip -> 0
        reason == LinkReason.RateLimited -> config.backoffMillis.last()
        else -> config.delayFor(failures)
    }

    fun hintFor(eventType: String?): LinkReason? = when (eventType) {
        "remote.off" -> LinkReason.RemoteOff
        "machine.restarting" -> LinkReason.Restarting
        else -> null
    }

    enum class Beat { Dead, Ping, Quiet }

    fun beat(nowMillis: Long, lastActivityMillis: Long, config: ConnectionConfig): Beat {
        val silence = nowMillis - lastActivityMillis
        return when {
            silence > config.deadAfterMillis -> Beat.Dead
            silence >= config.idlePingAfterMillis -> Beat.Ping
            else -> Beat.Quiet
        }
    }

    fun isDead(nowMillis: Long, lastActivityMillis: Long, deadAfterMillis: Long): Boolean =
        nowMillis - lastActivityMillis > deadAfterMillis
}

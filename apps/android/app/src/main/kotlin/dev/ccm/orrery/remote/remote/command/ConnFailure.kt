package dev.ccm.orrery.remote.remote.command

import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus

enum class ConnFailureKind { PhoneOffline, LinkDown, Unreachable, PeerSilent }

data class ConnFailure(val kind: ConnFailureKind, val reason: LinkReason = LinkReason.None) {
    val retryable: Boolean
        get() = kind != ConnFailureKind.PeerSilent
}

fun connFailure(link: LinkState, code: String): ConnFailure? {
    if (code != "offline") return null
    if (link.status == LinkStatus.Ready) return ConnFailure(ConnFailureKind.PeerSilent)
    if (link.reason == LinkReason.NetworkLost) return ConnFailure(ConnFailureKind.PhoneOffline)
    if (link.reason == LinkReason.None) return ConnFailure(ConnFailureKind.Unreachable)
    return ConnFailure(ConnFailureKind.LinkDown, link.reason)
}

package dev.ccm.orrery.remote.remote.link

enum class LinkStatus { Idle, Discovering, Handshaking, Ready, Reconnecting, Offline, ProtoTooOld, Revoked }

enum class LinkRoute { Lan, Relay }

enum class LinkReason {
    None,
    Background,
    NetworkLost,
    DesktopAbsent,
    RemoteOff,
    Restarting,
    TokenExpired,
    RateLimited,
    HandshakeFailed,
    NoRoute,
}

data class LinkState(
    val status: LinkStatus = LinkStatus.Idle,
    val route: LinkRoute? = null,
    val reason: LinkReason = LinkReason.None,
    val attempt: Int = 0,
    val retryInMillis: Long? = null,
    val retrySetAtMillis: Long? = null,
    val minProto: Int? = null,
) {
    val isTerminal: Boolean
        get() = status == LinkStatus.ProtoTooOld || status == LinkStatus.Revoked

    val isReady: Boolean
        get() = status == LinkStatus.Ready

    fun retryAtMillis(): Long? {
        val delay = retryInMillis ?: return null
        val setAt = retrySetAtMillis ?: return null
        return setAt + delay
    }
}

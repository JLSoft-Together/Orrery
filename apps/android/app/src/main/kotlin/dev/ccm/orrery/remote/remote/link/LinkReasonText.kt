package dev.ccm.orrery.remote.remote.link

import androidx.annotation.StringRes
import dev.ccm.orrery.remote.R

@StringRes
fun LinkReason.labelRes(): Int? = when (this) {
    LinkReason.DesktopAbsent -> R.string.reason_desktop_absent
    LinkReason.RemoteOff -> R.string.reason_remote_off
    LinkReason.Restarting -> R.string.reason_restarting
    LinkReason.TokenExpired -> R.string.reason_token_expired
    LinkReason.RateLimited -> R.string.reason_rate_limited
    LinkReason.NetworkLost -> R.string.reason_network_lost
    LinkReason.NoRoute -> R.string.reason_no_route
    LinkReason.HandshakeFailed -> R.string.reason_handshake_failed
    LinkReason.None, LinkReason.Background -> null
}

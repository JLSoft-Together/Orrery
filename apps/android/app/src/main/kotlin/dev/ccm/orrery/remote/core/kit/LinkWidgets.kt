package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Block
import androidx.compose.material.icons.rounded.CloudOff
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.Wifi
import androidx.compose.material.icons.outlined.Cloud
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus

@Composable
fun linkLabel(link: LinkState): String = when (link.status) {
    LinkStatus.Idle -> stringResource(R.string.link_idle)
    LinkStatus.Discovering -> stringResource(R.string.link_discovering)
    LinkStatus.Handshaking -> stringResource(R.string.link_handshaking)
    LinkStatus.Ready -> stringResource(if (link.route == LinkRoute.Relay) R.string.link_relay else R.string.link_lan)
    LinkStatus.Reconnecting -> stringResource(R.string.link_reconnecting, link.attempt)
    LinkStatus.Offline -> stringResource(R.string.link_offline)
    LinkStatus.ProtoTooOld -> stringResource(R.string.link_proto_too_old)
    LinkStatus.Revoked -> stringResource(R.string.link_revoked)
}

@Composable
fun reasonLabel(reason: LinkReason): String = when (reason) {
    LinkReason.DesktopAbsent -> stringResource(R.string.reason_desktop_absent)
    LinkReason.RemoteOff -> stringResource(R.string.reason_remote_off)
    LinkReason.Restarting -> stringResource(R.string.reason_restarting)
    LinkReason.TokenExpired -> stringResource(R.string.reason_token_expired)
    LinkReason.RateLimited -> stringResource(R.string.reason_rate_limited)
    LinkReason.NetworkLost -> stringResource(R.string.reason_network_lost)
    LinkReason.NoRoute -> stringResource(R.string.reason_no_route)
    LinkReason.HandshakeFailed -> stringResource(R.string.reason_handshake_failed)
    LinkReason.None, LinkReason.Background -> ""
}

val LinkState.isConnecting: Boolean
    get() = status == LinkStatus.Discovering || status == LinkStatus.Handshaking || status == LinkStatus.Reconnecting

private fun routeIcon(link: LinkState): ImageVector = if (link.route == LinkRoute.Relay) Icons.Outlined.Cloud else Icons.Rounded.Wifi

@Composable
fun LinkPill(link: LinkState, modifier: Modifier = Modifier, latencyMs: Int? = null) {
    val tone: ChipTone
    val icon: ImageVector
    var pulse = false
    when {
        link.status == LinkStatus.Ready -> {
            tone = if (link.route == LinkRoute.Relay) ChipTone.Info else ChipTone.Done
            icon = routeIcon(link)
        }
        link.isConnecting -> { tone = ChipTone.Waiting; icon = Icons.Rounded.Sync; pulse = true }
        link.isTerminal -> { tone = ChipTone.Error; icon = Icons.Rounded.Block }
        else -> { tone = ChipTone.Idle; icon = Icons.Rounded.CloudOff }
    }
    val base = linkLabel(link)
    val label = if (link.status == LinkStatus.Ready && link.route == LinkRoute.Lan && latencyMs != null) "$base, $latencyMs ms" else base
    OrreryChip(tone = tone, label = label, modifier = modifier, icon = icon, pulse = pulse)
}

@Composable
fun LinkChip(link: LinkState, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val icon: ImageVector
    val target: Color
    when {
        link.status == LinkStatus.Ready -> { icon = routeIcon(link); target = colors.done }
        link.isConnecting -> { icon = Icons.Rounded.Sync; target = colors.waiting }
        link.isTerminal -> { icon = Icons.Rounded.Block; target = colors.error }
        else -> { icon = Icons.Rounded.CloudOff; target = colors.idle }
    }
    val tint by animateColorAsState(target, Orrery.motion.base(), label = "link")
    Row(
        modifier = modifier
            .background(tint.copy(alpha = 0.14f), RoundedCornerShape(20.dp))
            .padding(horizontal = 8.dp, vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(icon, contentDescription = null, modifier = Modifier.size(14.dp), tint = tint)
        Spacer(Modifier.width(4.dp))
        Text(text = linkLabel(link), style = Orrery.type.chip.copy(color = tint), maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

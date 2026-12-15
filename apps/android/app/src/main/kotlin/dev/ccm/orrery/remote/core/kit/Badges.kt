package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.remote.link.LinkStatus

@Composable
fun OrreryIconTile(icon: ImageVector, active: Boolean, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val fill by animateColorAsState(if (active) colors.selection else colors.raised, Orrery.motion.base(), label = "tile")
    val radius = Orrery.shape.control
    val form = remember(radius) { RoundedCornerShape(radius) }
    Box(modifier.size(40.dp).background(fill, form), contentAlignment = Alignment.Center) {
        Icon(icon, contentDescription = null, modifier = Modifier.size(22.dp), tint = if (active) colors.accent else colors.inkFaint)
    }
}

@Composable
fun LinkDot(status: LinkStatus, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val target = when (status) {
        LinkStatus.Ready -> colors.done
        LinkStatus.Discovering, LinkStatus.Handshaking, LinkStatus.Reconnecting -> colors.waiting
        LinkStatus.Revoked, LinkStatus.ProtoTooOld -> colors.error
        LinkStatus.Idle, LinkStatus.Offline -> colors.idle
    }
    val tint by animateColorAsState(target, Orrery.motion.base(), label = "dot")
    Box(modifier.size(8.dp).background(tint, CircleShape))
}

@Composable
fun CountBadge(count: Int, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val text = if (count > 99) "99+" else count.toString()
    Text(
        text = text,
        style = Orrery.type.chip.copy(color = colors.waiting),
        modifier = modifier
            .background(colors.waiting.copy(alpha = 0.18f), CircleShape)
            .padding(horizontal = 6.dp, vertical = 1.dp),
    )
}

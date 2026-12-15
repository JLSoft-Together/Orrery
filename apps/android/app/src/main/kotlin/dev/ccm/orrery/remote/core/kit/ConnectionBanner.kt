package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CloudOff
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.remote.link.LinkState

fun LinkState.showsBanner(): Boolean = !isReady && !isTerminal

fun retryCountdownSeconds(link: LinkState, nowMillis: Long): Int? {
    val at = link.retryAtMillis() ?: return null

    return countdownSeconds(at, nowMillis)
}

@Composable
fun ConnectionBanner(
    link: LinkState,
    nowMillis: Long,
    onRetryNow: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val motion = Orrery.motion
    val visible = link.showsBanner()
    AnimatedVisibility(
        visible = visible,
        modifier = modifier,
        enter = expandVertically(motion.base()) + fadeIn(motion.base()),
        exit = shrinkVertically(motion.exit()) + fadeOut(motion.fast()),
    ) {
        BannerBody(link = link, nowMillis = nowMillis, onRetryNow = onRetryNow)
    }
}

@Composable
private fun BannerBody(link: LinkState, nowMillis: Long, onRetryNow: () -> Unit) {
    val colors = Orrery.colors
    val tint = if (link.isConnecting) colors.waiting else colors.idle
    val radius = Orrery.shape.card
    val form = remember(radius) { RoundedCornerShape(radius) }
    val reason = reasonLabel(link.reason)
    val seconds = retryCountdownSeconds(link, nowMillis)
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(bottom = 8.dp)
            .background(tint.copy(alpha = 0.1f), form)
            .border(Orrery.shape.hairline, tint.copy(alpha = 0.38f), form)
            .padding(start = 12.dp, top = 10.dp, end = 8.dp, bottom = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(Icons.Rounded.CloudOff, contentDescription = null, modifier = Modifier.size(20.dp), tint = tint)
        Spacer(Modifier.width(10.dp))
        Column(Modifier.weight(1f)) {
            Text(text = linkLabel(link), style = Orrery.type.titleSmall.copy(fontSize = Orrery.type.bodyStrong.fontSize))
            if (reason.isNotEmpty()) Text(text = reason, style = Orrery.type.caption)
            if (seconds != null) {
                Text(text = stringResource(R.string.offline_retry_in, seconds, link.attempt), style = Orrery.type.caption)
            }
        }
        OrreryButton(label = stringResource(R.string.kit_retry_now), onClick = onRetryNow, kind = ButtonKind.Ghost, expand = false)
    }
}

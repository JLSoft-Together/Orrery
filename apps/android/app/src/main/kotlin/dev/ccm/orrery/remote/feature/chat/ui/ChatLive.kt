package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material.icons.rounded.Compress
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Speed
import androidx.compose.material.icons.rounded.Stop
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.kit.PulseDot
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.ChatSys
import dev.ccm.orrery.remote.feature.chat.domain.ChatSysKind

@Composable
fun SysLine(item: ChatSys, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val (icon, tint) = when (item.kind) {
        ChatSysKind.Stop -> Icons.Rounded.Stop to colors.error
        ChatSysKind.Error -> Icons.Outlined.ErrorOutline to colors.error
        ChatSysKind.Limit -> Icons.Rounded.Speed to colors.waiting
        ChatSysKind.Compact -> Icons.Rounded.Compress to colors.inkMuted
    }
    val resources = LocalContext.current.resources
    Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Center, verticalAlignment = Alignment.CenterVertically) {
        Icon(icon, contentDescription = null, modifier = Modifier.size(14.dp), tint = tint)
        Spacer(Modifier.width(6.dp))
        Text(text = resources.sysText(item), style = Orrery.type.caption, textAlign = TextAlign.Center, modifier = Modifier.weight(1f, fill = false))
    }
}

@Composable
fun LiveLine(text: String, sinceMillis: Long?, nowMillis: Long, modifier: Modifier = Modifier) {
    Row(
        modifier.fillMaxWidth().height(28.dp).semantics { liveRegion = LiveRegionMode.Polite },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Spacer(Modifier.width(6.dp))
        PulseDot(color = Orrery.colors.working, size = 8.dp)
        Spacer(Modifier.width(16.dp))
        Text(text = text, style = Orrery.type.body, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
        if (sinceMillis != null) {
            Text(text = elapsedLabel(nowMillis - sinceMillis), style = Orrery.type.caption)
        }
    }
}

@Composable
fun WaitLine(label: String, modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth().height(28.dp), verticalAlignment = Alignment.CenterVertically) {
        Spacer(Modifier.width(4.dp))
        Icon(Icons.Rounded.Schedule, contentDescription = null, modifier = Modifier.size(16.dp), tint = Orrery.colors.waiting)
        Spacer(Modifier.width(12.dp))
        Text(text = label, style = Orrery.type.bodyStrong.copy(color = Orrery.colors.waiting), maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

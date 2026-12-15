package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.CloudOff
import androidx.compose.material.icons.rounded.MoreHoriz
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryRing
import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.core.kit.railLook
import dev.ccm.orrery.remote.core.kit.resolve
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.PaneRail
import dev.ccm.orrery.remote.feature.chat.domain.sameName

const val CONTEXT_RING_MIN = 70

fun showContextRing(pct: Int?): Boolean = pct != null && pct >= CONTEXT_RING_MIN

fun PaneRail.toRailState(): RailState = when (this) {
    PaneRail.Failed -> RailState.Failed
    PaneRail.Asked -> RailState.Asked
    PaneRail.Ended -> RailState.Ended
    PaneRail.Working -> RailState.Working
    PaneRail.Subagents -> RailState.Subagents
    PaneRail.Done -> RailState.Done
    PaneRail.Starting -> RailState.Starting
    PaneRail.Idle -> RailState.Idle
    PaneRail.Parked -> RailState.Parked
}

@Composable
fun ChatHeader(content: ChatContent?, online: Boolean, onBack: () -> Unit, onMore: () -> Unit, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val pane = content?.pane
    val look = remember(pane?.rail) { pane?.rail?.toRailState()?.let(::railLook) }
    val pct = content?.contextPct?.takeIf(::showContextRing)
    Row(
        modifier
            .fillMaxWidth()
            .background(colors.canvas)
            .statusBarsPadding()
            .defaultMinSize(minHeight = 56.dp)
            .padding(horizontal = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        OrreryIconButton(Icons.AutoMirrored.Rounded.ArrowBack, stringResource(R.string.back), onClick = onBack, modifier = Modifier.testTag("chat-back"))
        Column(Modifier.weight(1f), horizontalAlignment = Alignment.CenterHorizontally) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (pane != null) {
                    ChatGlyph(pane.agent, size = 16.dp)
                    Spacer(Modifier.width(6.dp))
                }
                Text(
                    text = pane?.title.orEmpty(),
                    style = Orrery.type.title,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f, fill = false).testTag("chat-title"),
                )
            }
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.Center) {
                if (pane != null && pane.isAgent && look != null) {
                    val tone = look.tone.resolve(colors)
                    Icon(look.icon, contentDescription = null, modifier = Modifier.size(12.dp), tint = tone)
                    Spacer(Modifier.width(3.dp))
                    Text(text = stringResource(look.label), style = Orrery.type.caption.copy(color = tone), maxLines = 1)
                    Spacer(Modifier.width(8.dp))
                }
                if (content != null && content.project.isNotEmpty() && pane != null && !sameName(content.project, pane.title)) {
                    Text(text = content.project, style = Orrery.type.caption, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false))
                }
                if (!online) {
                    Spacer(Modifier.width(8.dp))
                    Icon(Icons.Rounded.CloudOff, contentDescription = null, modifier = Modifier.size(12.dp), tint = colors.waiting)
                    Spacer(Modifier.width(3.dp))
                    Text(text = stringResource(R.string.chat_no_net), style = Orrery.type.caption.copy(color = colors.waiting), maxLines = 1, modifier = Modifier.testTag("chat-no-net"))
                }
            }
        }
        if (pct != null) OrreryRing(pct, stringResource(R.string.chat_context, pct), Modifier.padding(horizontal = 7.dp).testTag("chat-ring"))
        OrreryIconButton(Icons.Rounded.MoreHoriz, stringResource(R.string.chat_session), onClick = onMore, modifier = Modifier.testTag("chat-more"))
    }
}

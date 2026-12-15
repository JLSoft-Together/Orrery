package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CallSplit
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.quantityResource
import dev.ccm.orrery.remote.core.kit.AgentTile
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.RailChip
import dev.ccm.orrery.remote.core.kit.agentColor
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.workspace.domain.PaneFacts
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.domain.Rail
import dev.ccm.orrery.remote.feature.workspace.domain.previewLines
import dev.ccm.orrery.remote.core.kit.RailState

fun Rail.toKit(): RailState = when (this) {
    Rail.Failed -> RailState.Failed
    Rail.Asked -> RailState.Asked
    Rail.Ended -> RailState.Ended
    Rail.Working -> RailState.Working
    Rail.Subagents -> RailState.Subagents
    Rail.Done -> RailState.Done
    Rail.Starting -> RailState.Starting
    Rail.Idle -> RailState.Idle
    Rail.Parked -> RailState.Parked
}

@Composable
fun PanePreviewBox(pane: PaneInfo, facts: PaneFacts, maxLines: Int, modifier: Modifier = Modifier, minHeight: Dp = 0.dp) {
    val colors = Orrery.colors
    val subagents = if (pane.subagents > 0) stringResource(R.string.subagents_count, pane.subagents) else ""
    val status = stringResource(if (pane.rail == Rail.Idle) R.string.status_idle else R.string.status_starting)
    val lines = remember(pane, facts, subagents, status) { previewLines(pane, facts.tool, facts.toolSummary, subagents, status) }
    val form = remember { RoundedCornerShape(8.dp) }
    Box(
        modifier
            .fillMaxWidth()
            .defaultMinSize(minHeight = minHeight)
            .background(colors.well, form)
            .padding(12.dp),
    ) {
        Column {
            for (line in lines.take(maxLines)) {
                Text(
                    text = line,
                    style = Orrery.type.mono.copy(color = colors.wellInk),
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
fun PaneCard(pane: PaneInfo, facts: PaneFacts, onOpen: () -> Unit, onLongPress: () -> Unit, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    OrreryCard(
        modifier = modifier.testTag("pane-card-${pane.key}"),
        barColor = agentColor(pane.agent),
        onLongClick = onLongPress,
        padding = PaddingValues(start = 16.dp, top = 14.dp, end = 14.dp, bottom = 14.dp),
    ) {
        Column {
            Row(verticalAlignment = Alignment.Top) {
                AgentTile(pane.agent, size = 40.dp)
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text(text = pane.title, style = Orrery.type.titleSmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
                    if (pane.branch != null) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.Rounded.CallSplit, contentDescription = null, modifier = Modifier.size(14.dp), tint = colors.inkFaint)
                            Spacer(Modifier.width(4.dp))
                            Text(pane.branch, style = Orrery.type.mono.copy(color = colors.inkMuted), maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                }
                Spacer(Modifier.width(8.dp))
                RailChip(pane.rail.toKit())
            }
            Spacer(Modifier.height(12.dp))
            PanePreviewBox(pane, facts, maxLines = 6, minHeight = 120.dp)
            Spacer(Modifier.height(12.dp))
            OrreryButton(
                label = stringResource(R.string.ws_open_full),
                onClick = onOpen,
                icon = Icons.Rounded.Terminal,
                modifier = Modifier.testTag("pane-open-full"),
            )
        }
    }
}

@Composable
fun PaneGridCard(
    pane: PaneInfo,
    facts: PaneFacts,
    caption: String?,
    onOpen: () -> Unit,
    onLongPress: () -> Unit,
    modifier: Modifier = Modifier,
) {
    OrreryCard(
        modifier = modifier.fillMaxSize().testTag("grid-card-${pane.key}"),
        barColor = agentColor(pane.agent),
        onClick = onOpen,
        onLongClick = onLongPress,
        padding = PaddingValues(start = 14.dp, top = 12.dp, end = 12.dp, bottom = 12.dp),
    ) {
        Column(Modifier.fillMaxSize()) {
            if (caption != null) {
                Text(caption, style = Orrery.type.caption.copy(color = Orrery.colors.inkFaint), maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            Text(pane.title, style = Orrery.type.bodyStrong, maxLines = 2, overflow = TextOverflow.Ellipsis)
            Spacer(Modifier.height(6.dp))
            RailChip(pane.rail.toKit(), dense = true)
            Spacer(Modifier.height(8.dp))
            PanePreviewBox(pane, facts, maxLines = 3, modifier = Modifier.weight(1f))
        }
    }
}

@Composable
fun paneHint(count: Int): String = quantityResource(R.plurals.ws_pane_hint, count)

val GridCardHeight = 168.dp
val GridArrangement = Arrangement.spacedBy(12.dp)

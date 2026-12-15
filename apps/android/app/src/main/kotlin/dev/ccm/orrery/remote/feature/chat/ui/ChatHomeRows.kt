package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.core.kit.PulseDot
import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.core.kit.railLook
import dev.ccm.orrery.remote.core.kit.resolve
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.PaneRail
import dev.ccm.orrery.remote.feature.chat.domain.sameName

fun PaneRail.toKit(): RailState = when (this) {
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

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun ChatInboxRow(
    item: ChatRowUi,
    nowMillis: Long,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    onLongClick: (() -> Unit)? = null,
    footer: (@Composable () -> Unit)? = null,
) {
    val colors = Orrery.colors
    val row = item.row
    val pane = row.pane
    val look = remember(pane.rail) { railLook(pane.rail.toKit()) }
    val tone = look.tone.resolve(colors)
    val resources = LocalContext.current.resources
    val summary = remember(item.summary, look.label) { resources.summaryText(item.summary, look.label) }
    val showProject = row.project.isNotEmpty() && !sameName(row.project, pane.title)
    val showState = pane.isAgent && (row.working || row.waiting || pane.rail == PaneRail.Failed)
    val shape = remember { RoundedCornerShape(22.dp) }
    Column(modifier.fillMaxWidth().testTag("chat-row-${pane.key}")) {
        Row(
            Modifier
                .fillMaxWidth()
                .clip(shape)
                .combinedClickable(role = Role.Button, onClick = onClick, onLongClick = onLongClick)
                .defaultMinSize(minHeight = 68.dp)
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ChatGlyph(pane.agent, size = 40.dp, avatar = true)
            Spacer(Modifier.width(12.dp))
            Column(Modifier.weight(1f)) {
                Row(verticalAlignment = Alignment.Bottom) {
                    Text(
                        text = pane.title,
                        style = Orrery.type.body.copy(fontSize = 16.sp, fontWeight = FontWeight.Medium),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    if (showProject) {
                        Spacer(Modifier.width(8.dp))
                        Text(text = row.project, style = Orrery.type.caption, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.widthIn(max = 96.dp))
                    }
                    val at = row.atMillis
                    if (at != null) {
                        Spacer(Modifier.width(6.dp))
                        Text(text = elapsedLabel(nowMillis - at), style = Orrery.type.caption)
                    }
                }
                Spacer(Modifier.height(3.dp))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (showState) {
                        if (row.working) {
                            PulseDot(color = tone, size = 8.dp)
                        } else {
                            Icon(look.icon, contentDescription = null, modifier = Modifier.size(14.dp), tint = tone)
                        }
                        Spacer(Modifier.width(4.dp))
                        if (pane.rail == PaneRail.Failed) {
                            Text(text = resources.getString(look.label), style = Orrery.type.bodyStrong.copy(color = tone))
                            Spacer(Modifier.width(6.dp))
                        }
                    }
                    Text(text = summary, style = Orrery.type.body, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
                }
            }
        }
        if (footer != null) Box(Modifier.padding(start = 64.dp, end = 12.dp, bottom = 10.dp)) { footer() }
    }
}

@Composable
fun RowCard(modifier: Modifier = Modifier, accent: Color? = null, content: @Composable () -> Unit) {
    val colors = Orrery.colors
    val shape = remember { RoundedCornerShape(26.dp) }
    Column(
        modifier
            .fillMaxWidth()
            .background(colors.raised, shape)
            .then(if (accent != null) Modifier.border(Orrery.shape.hairline, accent.copy(alpha = 0.28f), shape) else Modifier)
            .padding(4.dp),
    ) { content() }
}

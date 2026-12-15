package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.draggable
import androidx.compose.foundation.gestures.rememberDraggableState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.AgentTile
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.RailChip
import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.core.kit.quietSize
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneFacts
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneInfo

fun railStateOf(rail: String): RailState = when (rail) {
    "failed" -> RailState.Failed
    "asked" -> RailState.Asked
    "ended" -> RailState.Ended
    "working" -> RailState.Working
    "subagents" -> RailState.Subagents
    "done" -> RailState.Done
    "starting" -> RailState.Starting
    "parked" -> RailState.Parked
    else -> RailState.Idle
}

@Composable
fun elapsedLabel(millis: Long): String {
    val s = maxOf(0L, millis / 1000)
    return when {
        s >= 3600 -> stringResource(R.string.duration_hours, (s / 3600).toInt()) + " " + stringResource(R.string.duration_minutes, ((s / 60) % 60).toInt())
        s >= 60 -> stringResource(R.string.duration_minutes, (s / 60).toInt()) + " " + stringResource(R.string.duration_seconds, (s % 60).toInt())
        else -> stringResource(R.string.duration_seconds, s.toInt())
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun PaneHeader(
    pane: TerminalPaneInfo,
    facts: TerminalPaneFacts,
    claimed: Boolean,
    modifier: Modifier = Modifier,
    compact: Boolean = false,
    nowMillis: () -> Long = System::currentTimeMillis,
    onActions: (() -> Unit)? = null,
    onSwipe: ((Int) -> Unit)? = null,
) {
    val c = Orrery.colors
    val swipe = if (onSwipe == null) {
        Modifier
    } else {
        Modifier.draggable(
            rememberDraggableState { },
            Orientation.Horizontal,
            onDragStopped = { v -> if (kotlin.math.abs(v) > 200f) onSwipe(if (v < 0) 1 else -1) },
        )
    }
    BoxWithConstraints(
        modifier
            .fillMaxWidth()
            .background(c.surface)
            .drawBehind { drawLine(c.line, Offset(0f, size.height), Offset(size.width, size.height), 1.dp.toPx()) }
            .then(swipe)
            .testTag("pane-header"),
    ) {
        val narrow = maxWidth < 360.dp
        if (compact) {
            Row(Modifier.padding(horizontal = 16.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                RailChip(railStateOf(pane.rail), dense = true)
                Spacer(Modifier.width(10.dp))
                Subtitle(pane, facts, nowMillis, Modifier.weight(1f))
                Spacer(Modifier.width(8.dp))
                Typer(claimed)
            }
        } else {
            Row(
                Modifier
                    .fillMaxWidth()
                    .combinedClickable(enabled = onActions != null, onLongClick = onActions, onClick = {})
                    .padding(start = 12.dp, top = 8.dp, end = 4.dp, bottom = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                AgentTile(pane.agent, size = 32.dp)
                Spacer(Modifier.width(10.dp))
                Column(Modifier.weight(1f)) {
                    Text(
                        pane.title,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        style = Orrery.type.body.copy(fontSize = 15.sp, fontWeight = FontWeight.SemiBold, color = c.ink),
                    )
                    Subtitle(pane, facts, nowMillis, Modifier.quietSize(Alignment.TopStart))
                }
                Spacer(Modifier.width(6.dp))
                Column(horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    RailChip(railStateOf(pane.rail), dense = true)
                    if (!narrow) Typer(claimed)
                }
                if (onActions != null) {
                    OrreryIconButton(Icons.Rounded.MoreVert, stringResource(R.string.more), onActions)
                } else {
                    Spacer(Modifier.width(8.dp))
                }
            }
        }
    }
}

@Composable
private fun Typer(claimed: Boolean) {
    val c = Orrery.colors
    val motion = Orrery.motion
    AnimatedContent(claimed, transitionSpec = { fadeIn(motion.base()) togetherWith fadeOut(motion.base()) }, label = "typer") { you ->
        Text(
            stringResource(if (you) R.string.typer_you else R.string.typer_view_only),
            style = Orrery.type.caption.copy(
                fontSize = 11.sp,
                color = if (you) c.accentInk else c.inkFaint,
                fontWeight = if (you) FontWeight.SemiBold else FontWeight.Normal,
            ),
        )
    }
}

@Composable
private fun Subtitle(pane: TerminalPaneInfo, facts: TerminalPaneFacts, nowMillis: () -> Long, modifier: Modifier) {
    val style = Orrery.type.mono.copy(fontSize = 12.sp, lineHeight = 16.sp, color = Orrery.colors.inkMuted)
    if (facts.hasTool) {
        val now by rememberNowMillis(active = facts.toolSinceMillis != null, clock = nowMillis)
        val since = facts.toolSinceMillis
        val time = if (since == null) "" else ", " + elapsedLabel(now - since)
        val detail = facts.toolSummary?.let { ", $it" }.orEmpty()
        Text("${facts.tool}$detail$time", modifier, maxLines = 1, overflow = TextOverflow.Ellipsis, style = style)
        return
    }
    val parts = buildList {
        pane.branch?.let { add(it) }
        if (pane.subagents > 0) add(pluralOrPlain(pane.subagents))
    }
    if (parts.isEmpty()) {
        Spacer(modifier.height(16.dp))
        return
    }
    Text(parts.joinToString(", "), modifier, maxLines = 1, overflow = TextOverflow.Ellipsis, style = style)
}

@Composable
private fun pluralOrPlain(count: Int): String = stringResource(R.string.subagents_count, count)

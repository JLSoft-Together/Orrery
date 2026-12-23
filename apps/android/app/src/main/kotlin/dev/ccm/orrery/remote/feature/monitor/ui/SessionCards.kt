package dev.ccm.orrery.remote.feature.monitor.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.CallSplit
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
import dev.ccm.orrery.remote.core.kit.AgentTile
import dev.ccm.orrery.remote.core.kit.OrreryDivider
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.RailChip
import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.core.kit.agentColor
import dev.ccm.orrery.remote.core.kit.quietSize
import dev.ccm.orrery.remote.core.kit.railLook
import dev.ccm.orrery.remote.core.kit.resolve
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSession
import dev.ccm.orrery.remote.feature.monitor.domain.shortElapsed

private fun toolLine(tool: String?, summary: String?): String? = tool?.let { listOfNotNull(it, summary).joinToString(", ") }

@Composable
fun SinceText(sinceMillis: Long?, nowMillis: Long, modifier: Modifier = Modifier) {
    if (sinceMillis == null) return
    Text(text = elapsedText(shortElapsed(nowMillis - sinceMillis)), style = monoStyle(muted = true).copy(color = Orrery.colors.inkFaint), modifier = modifier)
}

@Composable
fun SessionCard(
    session: MonitorSession,
    nowMillis: Long,
    onClick: () -> Unit,
    onLongClick: () -> Unit,
    modifier: Modifier = Modifier,
    external: Boolean = false,
    onAdopt: (() -> Unit)? = null,
) {
    val colors = Orrery.colors
    val strip = if (session.rail == RailState.Asked && session.waitingFor != null) session.waitingFor else toolLine(session.tool, session.toolSummary)
    val extra = if (strip == null && session.subagents.isNotEmpty()) stringResource(R.string.subagents_count, session.subagents.size) else null
    val line = strip ?: extra
    OrreryCard(
        modifier = modifier.testTag("mon-${session.terminalId}"),
        onClick = onClick,
        onLongClick = onLongClick,
        barColor = agentColor(session.provider),
        padding = PaddingValues(start = 16.dp, top = 14.dp, end = 14.dp, bottom = 14.dp),
    ) {
        Column(Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.Top) {
                AgentTile(session.provider)
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text(text = session.title, style = Orrery.type.titleSmall)
                    if (external) ExternalTag(Modifier.padding(top = 4.dp))
                    if (session.branch != null) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Icon(Icons.AutoMirrored.Rounded.CallSplit, contentDescription = null, modifier = Modifier.size(14.dp), tint = colors.inkFaint)
                            Spacer(Modifier.width(4.dp))
                            Text(text = session.branch, style = monoStyle(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                    }
                }
                Spacer(Modifier.width(8.dp))
                Column(horizontalAlignment = Alignment.End) {
                    RailChip(session.rail)
                    Spacer(Modifier.height(4.dp))
                    SinceText(session.statusSinceMillis, nowMillis)
                }
            }
            Box(Modifier.fillMaxWidth().quietSize()) {
                if (line != null) {
                    val tone = if (session.rail == RailState.Asked) colors.waiting else colors.inkMuted
                    Text(
                        text = "▸ $line",
                        style = monoStyle().copy(color = tone),
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier
                            .padding(top = 10.dp)
                            .fillMaxWidth()
                            .background(colors.raised, RoundedCornerShape(Orrery.shape.inner))
                            .padding(horizontal = 10.dp, vertical = 7.dp),
                    )
                }
            }
            if (onAdopt != null) AdoptButton(session.terminalId, onAdopt, Modifier.padding(top = 10.dp))
        }
    }
}

@Composable
fun SessionRow(
    session: MonitorSession,
    nowMillis: Long,
    first: Boolean,
    onClick: () -> Unit,
    onLongClick: () -> Unit,
    modifier: Modifier = Modifier,
    external: Boolean = false,
) {
    val colors = Orrery.colors
    val look = remember(session.rail) { railLook(session.rail) }
    val tint = look.tone.resolve(colors)
    val subagents = if (session.subagents.isNotEmpty()) stringResource(R.string.subagents_count, session.subagents.size) else null
    val sub = listOfNotNull(session.branch, subagents).joinToString(", ")
    Column(modifier.testTag("mon-${session.terminalId}")) {
        if (!first) OrreryDivider()
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .combinedClickable(onClick = onClick, onLongClick = onLongClick)
                .padding(horizontal = 14.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Icon(look.icon, contentDescription = stringResource(look.label), modifier = Modifier.size(20.dp), tint = tint)
            AgentTile(session.provider, size = 32.dp)
            Column(Modifier.weight(1f)) {
                Text(text = session.title, style = Orrery.type.bodyStrong)
                if (sub.isNotEmpty()) Text(text = sub, style = monoStyle(), maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            if (external) ExternalTag()
            SinceText(session.statusSinceMillis, nowMillis)
        }
    }
}

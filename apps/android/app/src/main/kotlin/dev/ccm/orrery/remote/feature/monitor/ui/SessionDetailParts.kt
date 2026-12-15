package dev.ccm.orrery.remote.feature.monitor.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.CallSplit
import androidx.compose.material.icons.rounded.Laptop
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.AgentTile
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryDivider
import dev.ccm.orrery.remote.core.kit.OrreryProgressBar
import dev.ccm.orrery.remote.core.kit.RailChip
import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.core.kit.agentLabel
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.monitor.domain.ActivityItem
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorAgent
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSession
import dev.ccm.orrery.remote.feature.monitor.domain.clockText
import dev.ccm.orrery.remote.feature.monitor.domain.compactCount
import dev.ccm.orrery.remote.feature.monitor.domain.isBadActivity

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SessionHead(session: MonitorSession, project: String, machine: String, modifier: Modifier = Modifier) {
    OrreryCard(modifier.fillMaxWidth()) {
        Column(Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                AgentTile(session.provider, size = 40.dp)
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text(text = agentLabel(session.provider), style = Orrery.type.title)
                    if (project.isNotEmpty()) Text(text = project, style = monoStyle(), maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
                RailChip(session.rail)
            }
            Spacer(Modifier.height(12.dp))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (session.branch != null) Fact(Icons.AutoMirrored.Rounded.CallSplit, session.branch, mono = true)
                val since = session.statusSinceMillis
                if (since != null) Fact(Icons.Rounded.Schedule, stringResource(R.string.detail_started, clockText(since)), mono = true)
                if (machine.isNotEmpty()) Fact(Icons.Rounded.Laptop, machine)
            }
        }
    }
}

@Composable
private fun Fact(icon: ImageVector, text: String, mono: Boolean = false) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Icon(icon, contentDescription = null, modifier = Modifier.size(16.dp), tint = Orrery.colors.inkFaint)
        Spacer(Modifier.width(6.dp))
        val style: TextStyle = if (mono) monoStyle(size = 13) else Orrery.type.caption.copy(color = Orrery.colors.inkMuted)
        Text(text = text, style = style, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
fun SessionFacts(session: MonitorSession, modifier: Modifier = Modifier) {
    val asked = session.rail == RailState.Asked && session.waitingFor != null
    val tool = session.tool?.let { listOfNotNull(it, session.toolSummary).joinToString(", ") }
    val pct = session.contextPct
    val tokens = session.totalTokens?.let { stringResource(R.string.v_tokens, compactCount(it.toLong())) }
    val meta = listOfNotNull(session.model, tokens).joinToString(", ")
    if (!asked && tool == null && pct == null && meta.isEmpty()) return
    OrreryCard(modifier.fillMaxWidth()) {
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            if (asked) {
                Column {
                    Text(text = stringResource(R.string.detail_waiting).uppercase(), style = Orrery.type.section.copy(color = Orrery.colors.waiting))
                    Text(text = session.waitingFor.orEmpty(), style = monoStyle(muted = false, size = 13))
                }
            }
            if (tool != null) {
                Column {
                    Text(text = stringResource(R.string.detail_tool).uppercase(), style = Orrery.type.section)
                    Text(text = tool, style = monoStyle(muted = false, size = 13))
                }
            }
            if (pct != null) ContextBar(pct)
            if (meta.isNotEmpty()) Text(text = meta, style = monoStyle())
        }
    }
}

@Composable
private fun ContextBar(percent: Int) {
    val colors = Orrery.colors
    val color = if (percent >= 85) colors.error else if (percent >= 65) colors.waiting else colors.working
    Row(verticalAlignment = Alignment.CenterVertically) {
        OrreryProgressBar(fraction = percent / 100f, color = color, modifier = Modifier.weight(1f).testTag("detail-context-bar"))
        Spacer(Modifier.width(8.dp))
        Text(text = stringResource(R.string.v_context_pct, percent), style = monoStyle())
    }
}

@Composable
fun SessionSubagents(session: MonitorSession, modifier: Modifier = Modifier) {
    if (session.subagents.isEmpty()) {
        Text(
            text = stringResource(R.string.detail_no_subagents),
            style = Orrery.type.body.copy(color = Orrery.colors.inkMuted),
            modifier = modifier.padding(start = 4.dp, top = 4.dp, end = 4.dp),
        )
        return
    }
    OrreryCard(modifier.fillMaxWidth(), padding = PaddingValues(0.dp)) {
        Column {
            session.subagents.forEachIndexed { index, agent ->
                if (index > 0) OrreryDivider()
                SubagentRow(agent)
            }
        }
    }
}

@Composable
private fun SubagentRow(agent: MonitorAgent) {
    val pct = agent.contextPct?.let { stringResource(R.string.v_context_pct, it) }
    val tokens = agent.totalTokens?.let { stringResource(R.string.v_tokens, compactCount(it.toLong())) }
    val detail = listOfNotNull(agent.tool, agent.toolSummary, pct, tokens).joinToString(", ")
    Row(
        modifier = Modifier.fillMaxWidth().padding(start = (14 + (agent.depth - 1) * 14).dp, top = 10.dp, end = 14.dp, bottom = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(text = agent.name ?: agent.id, style = Orrery.type.bodyStrong, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (detail.isNotEmpty()) Text(text = detail, style = monoStyle(), maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        Spacer(Modifier.width(8.dp))
        RailChip(agent.rail)
    }
}

@Composable
fun SessionActivity(items: List<ActivityItem>, modifier: Modifier = Modifier) {
    if (items.isEmpty()) {
        Text(
            text = stringResource(R.string.act_empty),
            style = Orrery.type.body.copy(color = Orrery.colors.inkMuted),
            modifier = modifier.padding(start = 4.dp, top = 4.dp, end = 4.dp),
        )
        return
    }
    OrreryCard(modifier.fillMaxWidth(), padding = PaddingValues(0.dp)) {
        Column {
            items.forEachIndexed { index, item ->
                if (index > 0) OrreryDivider()
                ActivityRow(item)
            }
        }
    }
}

@Composable
private fun ActivityRow(item: ActivityItem) {
    val colors = Orrery.colors
    val look = activityLook(item.kind)
    val bad = isBadActivity(item.kind)
    val label = look.label?.let { stringResource(it) } ?: item.kind
    Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 10.dp).testTag("act-${item.id}"), verticalAlignment = Alignment.Top) {
        Icon(look.icon, contentDescription = null, modifier = Modifier.padding(top = 1.dp).size(16.dp), tint = if (bad) colors.error else colors.inkFaint)
        Spacer(Modifier.width(10.dp))
        Column(Modifier.weight(1f)) {
            Text(text = label, style = Orrery.type.bodyStrong.copy(color = if (bad) colors.error else colors.ink))
            if (item.detail != null) Text(text = item.detail, style = monoStyle(), maxLines = 2, overflow = TextOverflow.Ellipsis)
        }
        Spacer(Modifier.width(8.dp))
        Text(text = clockText(item.atMillis), style = monoStyle())
    }
}

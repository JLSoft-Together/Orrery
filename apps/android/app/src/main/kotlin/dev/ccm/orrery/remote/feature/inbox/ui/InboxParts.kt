package dev.ccm.orrery.remote.feature.inbox.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.AgentTile
import dev.ccm.orrery.remote.core.kit.RailChip
import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.inbox.domain.InboxRow
import dev.ccm.orrery.remote.feature.inbox.domain.WAIT_KEYS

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
fun groupLabel(group: String): String = stringResource(
    when (group) {
        "menu" -> R.string.inbox_group_menu
        "permission" -> R.string.inbox_group_permission
        "question" -> R.string.inbox_group_question
        "clash" -> R.string.inbox_group_clash
        "error" -> R.string.inbox_group_error
        "note" -> R.string.inbox_group_note
        else -> R.string.inbox_group_done
    },
)

@Composable
fun waitLabel(text: String): String = when (text) {
    "permission" -> stringResource(R.string.inbox_reason_permission)
    "question", "other" -> stringResource(R.string.inbox_reason_question)
    else -> text
}

@Composable
fun reasonLabel(row: InboxRow): String {
    val text = row.text
    if (text != null) return waitLabel(text)
    return when (row.reason) {
        "menu" -> stringResource(R.string.inbox_reason_menu)
        "permission" -> stringResource(R.string.inbox_reason_permission)
        "question" -> stringResource(R.string.inbox_reason_question)
        "clash" -> stringResource(R.string.inbox_reason_clash, row.pane.file ?: "?", row.pane.peer ?: "?")
        "failed" -> stringResource(R.string.inbox_reason_failed)
        "loop" -> stringResource(R.string.inbox_reason_loop)
        "checks" -> stringResource(R.string.inbox_reason_checks)
        "stuck" -> stringResource(R.string.inbox_reason_stuck)
        "note" -> stringResource(R.string.inbox_reason_note)
        else -> stringResource(R.string.inbox_reason_done)
    }
}

@Composable
fun questionBody(row: InboxRow): String {
    if (row.reason == "menu" || row.reason == "question" || row.reason == "permission") {
        val pane = row.pane
        pane.menu?.question?.takeIf { it.isNotEmpty() }?.let { return it }
        pane.question?.takeIf { it.isNotEmpty() }?.let { return it }
        return waitLabel(pane.waitText ?: "question")
    }
    return reasonLabel(row)
}

@Composable
fun ageSuffix(sinceMillis: Long?, now: Long): String {
    if (sinceMillis == null) return ""
    val minutes = ((now - sinceMillis) / 60_000L).toInt().coerceAtLeast(0)
    val text = if (minutes >= 60) stringResource(R.string.duration_hours, minutes / 60) else stringResource(R.string.duration_minutes, minutes)
    return ", $text"
}

@Composable
fun PaneHead(agent: String?, title: String, subtitle: String, rail: String, modifier: Modifier = Modifier, header: String? = null) {
    Row(modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.Start) {
        AgentTile(agent, size = 32.dp)
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            if (header != null) Text(header, style = Orrery.type.label.copy(color = Orrery.colors.accentInk), maxLines = 1)
            Text(title, style = Orrery.type.titleSmall, maxLines = 1)
            Text(subtitle, style = Orrery.type.caption, maxLines = 2, modifier = Modifier.padding(top = 2.dp))
        }
        Spacer(Modifier.width(8.dp))
        RailChip(railStateOf(rail), dense = true)
    }
}

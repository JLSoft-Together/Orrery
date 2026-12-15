package dev.ccm.orrery.remote.feature.away.ui

import android.text.format.DateFormat
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.CheckCircleOutline
import androidx.compose.material.icons.outlined.Compress
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material.icons.outlined.CallSplit
import androidx.compose.material.icons.outlined.Schedule
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.away.domain.AwayGroup
import dev.ccm.orrery.remote.feature.away.domain.AwaySummary
import java.util.Date

fun awayIcon(group: AwayGroup): ImageVector = when (group) {
    AwayGroup.Done -> Icons.Outlined.CheckCircleOutline
    AwayGroup.Waiting -> Icons.Outlined.Schedule
    AwayGroup.Failed -> Icons.Outlined.ErrorOutline
    AwayGroup.AgentsDone, AwayGroup.AgentsFailed -> Icons.Outlined.CallSplit
    AwayGroup.Compact -> Icons.Outlined.Compress
}

@Composable
fun awayTone(group: AwayGroup): Color {
    val c = Orrery.colors
    return when (group) {
        AwayGroup.Done -> c.done
        AwayGroup.Waiting -> c.waiting
        AwayGroup.Failed, AwayGroup.AgentsFailed -> c.error
        AwayGroup.AgentsDone -> c.working
        AwayGroup.Compact -> c.inkMuted
    }
}

@Composable
fun awayLabel(group: AwayGroup, count: Int): String = stringResource(
    when (group) {
        AwayGroup.Done -> R.string.away_done
        AwayGroup.Waiting -> R.string.away_waiting
        AwayGroup.Failed -> R.string.away_failed
        AwayGroup.AgentsDone -> R.string.away_agents_done
        AwayGroup.AgentsFailed -> R.string.away_agents_failed
        AwayGroup.Compact -> R.string.away_compact
    },
    count,
)

@Composable
fun awayAgo(millis: Long): String {
    val minutes = (millis / 60_000L).toInt().coerceAtLeast(0)
    val hours = minutes / 60
    return if (hours > 0) {
        stringResource(R.string.duration_hours, hours) + " " + stringResource(R.string.duration_minutes, minutes % 60)
    } else {
        stringResource(R.string.duration_minutes, minutes)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun AwayCard(
    summary: AwaySummary,
    selected: AwayGroup?,
    onSelect: (AwayGroup) -> Unit,
    onSeen: () -> Unit,
    modifier: Modifier = Modifier,
    clockLabel: (Long) -> String = rememberClockLabel(),
) {
    val colors = Orrery.colors
    val form = remember { RoundedCornerShape(26.dp) }
    val groups = AwayGroup.entries.filter { summary.countOf(it) > 0 }
    Column(
        modifier
            .fillMaxWidth()
            .padding(top = 8.dp, bottom = 4.dp)
            .background(colors.raised, form)
            .border(Orrery.shape.hairline, colors.lineStrong, form)
            .padding(start = 16.dp, top = 14.dp, end = 8.dp, bottom = 6.dp)
            .testTag("away-card"),
    ) {
        Text(
            text = stringResource(R.string.away_title, clockLabel(summary.since), awayAgo(summary.awayMillis)),
            style = Orrery.type.titleSmall,
            modifier = Modifier.padding(end = 8.dp).testTag("away-title"),
        )
        FlowRow(
            modifier = Modifier.padding(top = 10.dp, end = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            for (group in groups) {
                val tone = awayTone(group)
                OrreryFilterChip(
                    label = awayLabel(group, summary.countOf(group)),
                    selected = selected == group,
                    onClick = { onSelect(group) },
                    enabled = summary.idsOf(group).isNotEmpty(),
                    leading = { Icon(awayIcon(group), contentDescription = null, tint = tone, modifier = Modifier.padding(end = 6.dp)) },
                    modifier = Modifier.testTag("away-chip-${group.name}"),
                )
            }
        }
        if (summary.partial) {
            Text(
                text = stringResource(R.string.away_partial),
                style = Orrery.type.caption,
                modifier = Modifier.padding(top = 10.dp, end = 8.dp).testTag("away-partial"),
            )
        }
        Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.CenterEnd) {
            OrreryButton(
                label = stringResource(R.string.away_seen),
                onClick = onSeen,
                kind = ButtonKind.Ghost,
                expand = false,
                modifier = Modifier.testTag("away-seen"),
            )
        }
    }
}

@Composable
fun rememberClockLabel(): (Long) -> String {
    val context = LocalContext.current
    val format = remember(context) { DateFormat.getTimeFormat(context) }
    return remember(format) { { millis: Long -> format.format(Date(millis)) } }
}

package dev.ccm.orrery.remote.feature.machinestate.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Description
import androidx.compose.material.icons.outlined.FolderOpen
import androidx.compose.material.icons.outlined.Input
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Timeline
import androidx.compose.material.icons.rounded.ArrowDownward
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.CallSplit
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.ShimmerHost
import dev.ccm.orrery.remote.core.kit.SkeletonBlock
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.machinestate.domain.ProjectState
import dev.ccm.orrery.remote.feature.machinestate.domain.StateElapsedUnit
import dev.ccm.orrery.remote.feature.machinestate.domain.stateElapsed

@Composable
fun StateSkeleton(modifier: Modifier = Modifier) {
    ShimmerHost(modifier.testTag("state-skeleton")) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            for (fraction in listOf(0.5f, 0.8f, 0.65f)) {
                SkeletonBlock(Modifier.fillMaxWidth(fraction), height = 14.dp)
            }
        }
    }
}

@Composable
private fun SyncPart(icon: ImageVector, value: Long, tint: Color, label: String) {
    Row(Modifier.semantics { contentDescription = label }, verticalAlignment = Alignment.CenterVertically) {
        Icon(icon, contentDescription = null, tint = tint, modifier = Modifier.size(14.dp))
        Spacer(Modifier.width(2.dp))
        Text(value.toString(), style = Orrery.type.label.copy(color = tint))
    }
}

@Composable
fun SyncBadge(project: ProjectState, modifier: Modifier = Modifier) {
    val ahead = project.ahead
    val behind = project.behind
    Row(modifier, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        if (ahead != null) {
            SyncPart(Icons.Rounded.ArrowUpward, ahead, Orrery.colors.diffAdd, stringResource(R.string.ms_ahead, ahead))
        }
        if (behind != null) {
            SyncPart(Icons.Rounded.ArrowDownward, behind, Orrery.colors.waiting, stringResource(R.string.ms_behind, behind))
        }
    }
}

@Composable
private fun elapsedText(millis: Long): String {
    val elapsed = stateElapsed(millis)
    return when (elapsed.unit) {
        StateElapsedUnit.LessThanMinute -> stringResource(R.string.duration_less_than_minute)
        StateElapsedUnit.Minutes -> stringResource(R.string.duration_minutes, elapsed.value)
        StateElapsedUnit.Hours -> stringResource(R.string.duration_hours, elapsed.value)
        StateElapsedUnit.Days -> stringResource(R.string.duration_days, elapsed.value)
    }
}

@Composable
private fun IconLine(icon: ImageVector, tint: Color, modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    Row(modifier.padding(top = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        Icon(icon, contentDescription = null, tint = tint, modifier = Modifier.size(14.dp))
        Spacer(Modifier.width(4.dp))
        content()
    }
}

@Composable
fun ProjectRow(
    project: ProjectState,
    canSend: Boolean,
    sending: Boolean,
    nowMillis: Long,
    onHandoff: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = Orrery.colors
    val handoff = project.handoff
    Column(modifier.fillMaxWidth().padding(top = 10.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(Icons.Outlined.FolderOpen, contentDescription = null, tint = colors.inkMuted, modifier = Modifier.size(16.dp))
            Spacer(Modifier.width(6.dp))
            Text(project.name, style = Orrery.type.bodyStrong, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false))
            if (project.branch != null) {
                Spacer(Modifier.width(8.dp))
                Icon(Icons.Rounded.CallSplit, contentDescription = null, tint = colors.inkMuted, modifier = Modifier.size(14.dp))
                Spacer(Modifier.width(2.dp))
                Text(project.branch, style = Orrery.type.caption, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false))
            }
            if (project.hasSync) SyncBadge(project, Modifier.padding(start = 8.dp))
        }
        if (handoff != null) {
            IconLine(Icons.Outlined.Description, colors.inkMuted) {
                Text(
                    stringResource(R.string.ms_handoff_line, handoff.name, elapsedText(nowMillis - handoff.atMs)),
                    style = Orrery.type.caption,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        if (project.pipeline > 0) {
            IconLine(Icons.Outlined.Timeline, colors.waiting) {
                Text(stringResource(R.string.ms_pipeline, project.pipeline), style = Orrery.type.caption.copy(color = colors.waiting))
            }
        }
        if (project.canHandoff) {
            OrreryButton(
                label = stringResource(R.string.ms_open_handoff),
                onClick = if (canSend && !sending) onHandoff else null,
                icon = Icons.Outlined.Input,
                kind = ButtonKind.Secondary,
                loading = sending,
                expand = false,
                modifier = Modifier.padding(top = 6.dp).testTag("handoff-${project.name}"),
            )
            if (!canSend) {
                IconLine(Icons.Outlined.Lock, colors.inkMuted) {
                    Text(stringResource(R.string.ms_need_full), style = Orrery.type.caption)
                }
            }
        }
    }
}

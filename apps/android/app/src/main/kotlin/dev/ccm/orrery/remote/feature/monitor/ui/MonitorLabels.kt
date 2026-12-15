package dev.ccm.orrery.remote.feature.monitor.ui

import androidx.annotation.StringRes
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.AccountTree
import androidx.compose.material.icons.outlined.Build
import androidx.compose.material.icons.outlined.Cancel
import androidx.compose.material.icons.outlined.CheckCircle
import androidx.compose.material.icons.outlined.Circle
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material.icons.outlined.PauseCircle
import androidx.compose.material.icons.outlined.Shield
import androidx.compose.material.icons.rounded.CleaningServices
import androidx.compose.material.icons.rounded.Compress
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Stop
import androidx.compose.material.icons.rounded.SwapHoriz
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.monitor.domain.Elapsed
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorFilter
import kotlinx.coroutines.delay

@Composable
fun filterLabel(filter: MonitorFilter, count: Int): String = when (filter) {
    MonitorFilter.All -> stringResource(R.string.mon_filter_all, count)
    MonitorFilter.Running -> stringResource(R.string.mon_filter_running, count)
    MonitorFilter.Waiting -> stringResource(R.string.mon_filter_waiting, count)
    MonitorFilter.Idle -> stringResource(R.string.mon_filter_idle, count)
}

@Composable
fun elapsedText(elapsed: Elapsed): String = when (elapsed) {
    Elapsed.LessThanMinute -> stringResource(R.string.duration_less_than_minute)
    is Elapsed.Minutes -> stringResource(R.string.duration_minutes, elapsed.n)
    is Elapsed.Hours -> stringResource(R.string.duration_hours, elapsed.n)
    is Elapsed.Days -> stringResource(R.string.duration_days, elapsed.n)
}

data class ActivityLook(val icon: ImageVector, @StringRes val label: Int?)

fun activityLook(kind: String): ActivityLook = when (kind) {
    "terminal.started" -> ActivityLook(Icons.Rounded.PlayArrow, R.string.act_started)
    "terminal.ended" -> ActivityLook(Icons.Rounded.Stop, R.string.act_ended)
    "terminal.renamed" -> ActivityLook(Icons.Rounded.Edit, R.string.act_renamed)
    "terminal.status" -> ActivityLook(Icons.Rounded.SwapHoriz, R.string.act_status)
    "session.cleared" -> ActivityLook(Icons.Rounded.CleaningServices, R.string.act_cleared)
    "terminal.compacted" -> ActivityLook(Icons.Rounded.Compress, R.string.act_compacted)
    "agent.started" -> ActivityLook(Icons.Outlined.AccountTree, R.string.act_agent_started)
    "agent.completed" -> ActivityLook(Icons.Outlined.CheckCircle, R.string.act_agent_done)
    "agent.failed" -> ActivityLook(Icons.Outlined.ErrorOutline, R.string.act_agent_failed)
    "agent.cancelled" -> ActivityLook(Icons.Outlined.Cancel, R.string.act_agent_cancelled)
    "tool.started" -> ActivityLook(Icons.Outlined.Build, R.string.act_tool)
    "tool.failed" -> ActivityLook(Icons.Outlined.ErrorOutline, R.string.act_tool_failed)
    "turn.started" -> ActivityLook(Icons.Rounded.PlayArrow, R.string.act_turn_started)
    "turn.completed" -> ActivityLook(Icons.Outlined.CheckCircle, R.string.act_turn_done)
    "turn.failed" -> ActivityLook(Icons.Outlined.ErrorOutline, R.string.act_turn_failed)
    "turn.interrupted" -> ActivityLook(Icons.Outlined.PauseCircle, R.string.act_turn_stopped)
    "sensitive" -> ActivityLook(Icons.Outlined.Shield, R.string.act_sensitive)
    else -> ActivityLook(Icons.Outlined.Circle, null)
}

@Composable
fun monoStyle(muted: Boolean = true, size: Int = 12): TextStyle {
    val base = Orrery.type.mono
    return base.copy(
        color = if (muted) Orrery.colors.inkMuted else Orrery.colors.ink,
        fontSize = size.sp,
    )
}

@Composable
fun rememberNowMillis(periodMillis: Long): State<Long> = produceState(System.currentTimeMillis(), periodMillis) {
    while (true) {
        delay(periodMillis)
        value = System.currentTimeMillis()
    }
}

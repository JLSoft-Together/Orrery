package dev.ccm.orrery.remote.core.kit

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.AccountTree
import androidx.compose.material.icons.outlined.Hexagon
import androidx.compose.material.icons.outlined.Nightlight
import androidx.compose.material.icons.outlined.PauseCircle
import androidx.compose.material.icons.outlined.StopCircle
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.AutoMode
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.HourglassTop
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery

enum class RailState { Working, Subagents, Asked, Failed, Done, Starting, Ended, Parked, Idle }

@Immutable
data class RailLook(val tone: ChipTone, val icon: ImageVector, @StringRes val label: Int, val pulse: Boolean = false)

fun railLook(state: RailState): RailLook = when (state) {
    RailState.Working, RailState.Subagents -> RailLook(ChipTone.Working, Icons.Rounded.AutoMode, R.string.status_working, pulse = true)
    RailState.Asked -> RailLook(ChipTone.Waiting, Icons.Rounded.Schedule, R.string.chip_waiting)
    RailState.Failed -> RailLook(ChipTone.Error, Icons.Rounded.WarningAmber, R.string.status_failed)
    RailState.Done -> RailLook(ChipTone.Done, Icons.Rounded.Check, R.string.status_done)
    RailState.Starting -> RailLook(ChipTone.Idle, Icons.Rounded.HourglassTop, R.string.status_starting)
    RailState.Ended -> RailLook(ChipTone.Idle, Icons.Outlined.StopCircle, R.string.status_ended)
    RailState.Parked -> RailLook(ChipTone.Idle, Icons.Outlined.PauseCircle, R.string.status_parked)
    RailState.Idle -> RailLook(ChipTone.Idle, Icons.Outlined.Nightlight, R.string.status_idle)
}

@Composable
fun RailChip(state: RailState, modifier: Modifier = Modifier, dense: Boolean = false) {
    val look = remember(state) { railLook(state) }
    OrreryChip(tone = look.tone, label = stringResource(look.label), modifier = modifier, icon = look.icon, pulse = look.pulse, dense = dense)
}

@Composable
fun agentColor(agent: String?): Color {
    val colors = Orrery.colors
    return when (agent) {
        "claude" -> colors.agentClaude
        "codex" -> colors.agentCodex
        else -> colors.agentShell
    }
}

fun agentIcon(agent: String?): ImageVector = when (agent) {
    "claude" -> Icons.Rounded.AutoAwesome
    "codex" -> Icons.Outlined.Hexagon
    else -> Icons.Rounded.Terminal
}

fun agentLabel(agent: String?): String = when (agent) {
    "claude" -> "Claude"
    "codex" -> "Codex"
    "deepseek" -> "DeepSeek"
    else -> "Shell"
}

@Composable
fun AgentTile(agent: String?, modifier: Modifier = Modifier, size: Dp = 36.dp) {
    val color = agentColor(agent)
    Box(
        modifier = modifier
            .size(size)
            .background(color.copy(alpha = 0.14f), RoundedCornerShape(Orrery.shape.control)),
        contentAlignment = Alignment.Center,
    ) {
        Icon(agentIcon(agent), contentDescription = null, modifier = Modifier.size(size * 0.55f), tint = color)
    }
}

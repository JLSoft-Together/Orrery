package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.Crossfade
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Circle
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryColors

enum class ChipTone { Working, Waiting, Done, Error, Idle, Info, Accent, AgentClaude, AgentCodex, AgentShell }

fun ChipTone.resolve(colors: OrreryColors): Color = when (this) {
    ChipTone.Working -> colors.working
    ChipTone.Waiting -> colors.waiting
    ChipTone.Done -> colors.done
    ChipTone.Error -> colors.error
    ChipTone.Idle -> colors.idle
    ChipTone.Info -> colors.info
    ChipTone.Accent -> colors.accentInk
    ChipTone.AgentClaude -> colors.agentClaude
    ChipTone.AgentCodex -> colors.agentCodex
    ChipTone.AgentShell -> colors.agentShell
}

private val pill = RoundedCornerShape(percent = 50)

@Composable
fun OrreryChip(
    tone: ChipTone,
    label: String,
    modifier: Modifier = Modifier,
    icon: ImageVector? = null,
    pulse: Boolean = false,
    dense: Boolean = false,
) {
    val motion = Orrery.motion
    val tint by animateColorAsState(tone.resolve(Orrery.colors), motion.base(), label = "tone")
    Row(
        modifier = modifier
            .border(Orrery.shape.hairline, tint.copy(alpha = 0.38f), pill)
            .padding(horizontal = if (dense) 7.dp else 9.dp, vertical = if (dense) 2.dp else 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AnimatedContent(
            targetState = if (pulse) null else (icon ?: Icons.Filled.Circle),
            transitionSpec = {
                (fadeIn(motion.base()) + scaleIn(motion.base(), initialScale = 0.7f)) togetherWith
                    (fadeOut(motion.fast()) + scaleOut(motion.fast(), targetScale = 0.7f))
            },
            label = "glyph",
        ) { glyph ->
            if (glyph == null) PulseDot(color = tint) else Icon(glyph, contentDescription = null, modifier = Modifier.size(14.dp), tint = tint)
        }
        Spacer(Modifier.width(5.dp))
        Crossfade(targetState = label, animationSpec = motion.base(), label = "label") { text ->
            Text(text = text, style = Orrery.type.chip.copy(color = tint), maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
        }
    }
}

@Composable
fun StatusBadge(
    tone: ChipTone,
    label: String,
    icon: ImageVector,
    modifier: Modifier = Modifier,
    pulse: Boolean = false,
    dense: Boolean = false,
) {
    OrreryChip(tone = tone, label = label, modifier = modifier, icon = icon, pulse = pulse, dense = dense)
}

package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

enum class RoundTone { Accent, Ink, Quiet }

@Composable
fun OrreryRoundButton(
    icon: ImageVector,
    contentDescription: String,
    onClick: (() -> Unit)?,
    modifier: Modifier = Modifier,
    tone: RoundTone = RoundTone.Quiet,
    size: Dp = 44.dp,
    busy: Boolean = false,
) {
    val colors = Orrery.colors
    val enabled = onClick != null
    val bg = when {
        tone == RoundTone.Accent && enabled -> colors.accent
        tone == RoundTone.Ink && enabled -> colors.ink
        else -> colors.raised
    }
    val fg = when {
        tone == RoundTone.Accent && enabled -> colors.onAccent
        tone == RoundTone.Ink && enabled -> colors.surface
        enabled -> colors.inkMuted
        else -> colors.inkFaint
    }
    val source = remember { MutableInteractionSource() }
    Box(
        modifier = modifier
            .size(size)
            .pressScale(source, 0.92f, enabled)
            .clip(CircleShape)
            .background(bg, CircleShape)
            .clickable(interactionSource = source, indication = ripple(), enabled = enabled, role = Role.Button) { onClick?.invoke() }
            .semantics { this.contentDescription = contentDescription },
        contentAlignment = Alignment.Center,
    ) {
        if (busy) {
            CircularProgressIndicator(modifier = Modifier.size(20.dp), color = fg, strokeWidth = 2.dp)
        } else {
            Icon(imageVector = icon, contentDescription = null, modifier = Modifier.size(21.dp), tint = fg)
        }
    }
}

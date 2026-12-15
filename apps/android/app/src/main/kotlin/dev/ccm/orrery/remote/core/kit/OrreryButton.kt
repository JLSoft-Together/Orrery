package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

enum class ButtonKind { Primary, Secondary, Ghost, Danger }

@Composable
fun OrreryButton(
    label: String,
    onClick: (() -> Unit)?,
    modifier: Modifier = Modifier,
    icon: ImageVector? = null,
    kind: ButtonKind = ButtonKind.Primary,
    loading: Boolean = false,
    expand: Boolean = true,
) {
    val colors = Orrery.colors
    val shape = Orrery.shape
    val enabled = onClick != null && !loading
    val motion = Orrery.motion
    val fadeSpec = remember(motion) { motion.fast<Float>() }
    val bg: Color
    val fg: Color
    val side: Color?
    when (kind) {
        ButtonKind.Primary -> { bg = colors.accent; fg = colors.onAccent; side = null }
        ButtonKind.Secondary -> { bg = colors.control; fg = colors.ink; side = colors.lineStrong }
        ButtonKind.Ghost -> { bg = Color.Transparent; fg = colors.accentInk; side = null }
        ButtonKind.Danger -> { bg = Color.Transparent; fg = colors.error; side = colors.error.copy(alpha = 0.38f) }
    }
    val form = remember(shape.control) { RoundedCornerShape(shape.control) }
    val source = remember { MutableInteractionSource() }
    Row(
        modifier = modifier
            .then(if (expand) Modifier.fillMaxWidth() else Modifier)
            .alpha(if (onClick == null) 0.45f else 1f)
            .pressScale(source, 0.97f, enabled)
            .clip(form)
            .background(bg)
            .then(if (side != null) Modifier.border(shape.hairline, side, form) else Modifier)
            .clickable(interactionSource = source, indication = ripple(), enabled = enabled, role = Role.Button) { onClick?.invoke() }
            .defaultMinSize(minHeight = shape.touch + 4.dp, minWidth = shape.touch)
            .padding(horizontal = Orrery.spacing.lg),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AnimatedContent(
            targetState = if (loading) 1 else if (icon != null) 2 else 0,
            transitionSpec = { fadeIn(fadeSpec) togetherWith fadeOut(fadeSpec) },
            label = "leading",
        ) { state ->
            when (state) {
                1 -> CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp, color = fg)
                2 -> Icon(imageVector = icon!!, contentDescription = null, modifier = Modifier.size(18.dp), tint = fg)
                else -> Spacer(Modifier.width(0.dp))
            }
        }
        if (loading || icon != null) Spacer(Modifier.width(Orrery.spacing.sm))
        Text(text = label, style = Orrery.type.button.copy(color = fg), maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

@Composable
fun OrreryIconButton(
    icon: ImageVector,
    contentDescription: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tint: Color = Orrery.colors.ink,
    enabled: Boolean = true,
) {
    val source = remember { MutableInteractionSource() }
    Box(
        modifier = modifier
            .alpha(if (enabled) 1f else 0.45f)
            .size(Orrery.shape.touch + 4.dp)
            .pressScale(source, 0.92f, enabled)
            .clip(CircleShape)
            .clickable(interactionSource = source, indication = ripple(bounded = false), enabled = enabled, role = Role.Button, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Icon(imageVector = icon, contentDescription = contentDescription, modifier = Modifier.size(24.dp), tint = tint)
    }
}

@Composable
fun ViewModeButton(
    alternate: Boolean,
    primaryIcon: ImageVector,
    alternateIcon: ImageVector,
    contentDescription: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    OrreryIconButton(
        icon = if (alternate) alternateIcon else primaryIcon,
        contentDescription = contentDescription,
        onClick = onClick,
        modifier = modifier,
    )
}

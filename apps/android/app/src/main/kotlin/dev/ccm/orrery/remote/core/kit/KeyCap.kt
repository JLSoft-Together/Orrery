package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.core.theme.Orrery

enum class KeyCapState { Plain, Armed, Locked }

@Composable
fun KeyCap(
    description: String,
    onClick: (() -> Unit)?,
    modifier: Modifier = Modifier,
    label: String? = null,
    icon: ImageVector? = null,
    state: KeyCapState = KeyCapState.Plain,
    toggle: Boolean = false,
) {
    val c = Orrery.colors
    val motion = Orrery.motion
    val enabled = onClick != null
    val source = remember { MutableInteractionSource() }
    val down by source.collectIsPressedAsState()
    val locked = enabled && state == KeyCapState.Locked
    val armed = enabled && state != KeyCapState.Plain
    val fg = when {
        !enabled -> c.inkFaint
        locked -> c.onAccent
        armed -> c.accentInk
        else -> c.ink
    }
    val fillTarget = when {
        locked -> c.accent
        armed || down -> c.accent.copy(alpha = 0.14f)
        else -> c.control
    }
    val edgeTarget = if (armed || down) c.accent.copy(alpha = if (armed) 0.9f else 0.5f) else c.lineStrong
    val fill by animateColorAsState(fillTarget, motion.fast(), label = "keyFill")
    val edge by animateColorAsState(edgeTarget, motion.fast(), label = "keyEdge")
    val radius = Orrery.shape.control
    val form = remember(radius) { RoundedCornerShape(radius) }
    val stateText = if (toggle) (if (armed) "on" else "off") else null
    Box(
        modifier = modifier
            .defaultMinSize(minWidth = 44.dp, minHeight = 44.dp)
            .pressScale(source, 0.94f, enabled)
            .clip(form)
            .background(fill)
            .border(if (armed) 1.5.dp else 1.dp, edge, form)
            .clickable(interactionSource = source, indication = ripple(), enabled = enabled, role = Role.Button) { onClick?.invoke() }
            .semantics {
                contentDescription = description
                if (stateText != null) stateDescription = stateText
            }
            .padding(horizontal = 4.dp),
        contentAlignment = Alignment.Center,
    ) {
        if (icon != null) {
            Icon(imageVector = icon, contentDescription = null, modifier = Modifier.size(20.dp), tint = fg)
        } else if (label != null) {
            Text(
                text = label,
                style = Orrery.type.mono.copy(fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = fg),
                maxLines = 1,
                softWrap = false,
                overflow = TextOverflow.Clip,
            )
        }
    }
}

@Composable
fun FloatingNotice(icon: ImageVector, text: String, modifier: Modifier = Modifier) {
    val radius = 12.dp
    val form = remember { RoundedCornerShape(radius) }
    Box(modifier.padding(12.dp).clip(form).background(Color.Black.copy(alpha = 0.78f)).padding(horizontal = 12.dp, vertical = 8.dp)) {
        androidx.compose.foundation.layout.Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(imageVector = icon, contentDescription = null, modifier = Modifier.size(18.dp), tint = Color.White)
            androidx.compose.foundation.layout.Spacer(Modifier.size(8.dp))
            Text(text = text, style = Orrery.type.body.copy(color = Color.White))
        }
    }
}

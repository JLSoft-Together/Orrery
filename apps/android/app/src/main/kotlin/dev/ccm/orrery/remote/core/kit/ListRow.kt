package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun ListRow(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    leading: (@Composable () -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
    selected: Boolean = false,
    danger: Boolean = false,
    enabled: Boolean = true,
    onClick: (() -> Unit)? = null,
) {
    val colors = Orrery.colors
    val radius = Orrery.shape.card
    val form = remember(radius) { RoundedCornerShape(radius) }
    val source = remember { MutableInteractionSource() }
    Row(
        modifier = modifier
            .fillMaxWidth()
            .alpha(if (enabled) 1f else 0.45f)
            .clip(form)
            .background(if (selected) colors.selection else colors.surface)
            .border(Orrery.shape.hairline, if (selected) colors.accent.copy(alpha = 0.5f) else colors.line, form)
            .semantics { this.selected = selected }
            .then(if (onClick != null) Modifier.clickable(interactionSource = source, indication = ripple(), enabled = enabled, role = Role.Button, onClick = onClick) else Modifier)
            .defaultMinSize(minHeight = Orrery.shape.touch + Orrery.spacing.lg)
            .padding(horizontal = Orrery.spacing.lg, vertical = Orrery.spacing.md),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (leading != null) {
            leading()
            Spacer(Modifier.width(Orrery.spacing.md))
        }
        Column(Modifier.weight(1f)) {
            Text(text = title, style = if (danger) Orrery.type.titleSmall.copy(color = colors.error) else Orrery.type.titleSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (subtitle != null) Text(text = subtitle, style = Orrery.type.caption, maxLines = 2, overflow = TextOverflow.Ellipsis)
        }
        if (trailing != null) {
            Spacer(Modifier.width(Orrery.spacing.md))
            trailing()
        }
    }
}

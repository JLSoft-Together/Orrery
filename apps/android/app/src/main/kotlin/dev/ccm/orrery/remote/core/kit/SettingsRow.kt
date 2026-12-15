package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun SettingsGroup(modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    OrreryCard(modifier = modifier.fillMaxWidth(), padding = androidx.compose.foundation.layout.PaddingValues(0.dp)) {
        Column(Modifier.fillMaxWidth()) { content() }
    }
}

@Composable
fun SettingsDivider() {
    HorizontalDivider(color = Orrery.colors.line, thickness = Orrery.shape.hairline)
}

@Composable
fun SettingsRow(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    value: String? = null,
    icon: ImageVector? = null,
    enabled: Boolean = true,
    danger: Boolean = false,
    chevron: Boolean = true,
    onClick: (() -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
) {
    val colors = Orrery.colors
    val clickable = if (onClick != null) Modifier.clip(RoundedCornerShape(Orrery.shape.card)).clickable(enabled = enabled, role = Role.Button, onClick = onClick) else Modifier
    Row(
        modifier = modifier
            .fillMaxWidth()
            .alpha(if (enabled) 1f else 0.45f)
            .then(clickable)
            .defaultMinSize(minHeight = Orrery.shape.touch + Orrery.spacing.lg)
            .padding(horizontal = Orrery.spacing.lg, vertical = Orrery.spacing.md),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (icon != null) {
            Icon(icon, contentDescription = null, tint = if (danger) colors.error else colors.accentInk, modifier = Modifier.size(20.dp))
            Spacer(Modifier.width(Orrery.spacing.md))
        }
        Column(Modifier.weight(1f)) {
            Text(
                text = title,
                style = if (danger) Orrery.type.titleSmall.copy(color = colors.error) else Orrery.type.titleSmall,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            if (subtitle != null) Text(text = subtitle, style = Orrery.type.caption, maxLines = 3, overflow = TextOverflow.Ellipsis)
        }
        if (value != null) {
            Spacer(Modifier.width(Orrery.spacing.md))
            Text(text = value, style = Orrery.type.body.copy(color = colors.inkMuted), maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(0.6f, fill = false))
        }
        if (trailing != null) {
            Spacer(Modifier.width(Orrery.spacing.md))
            trailing()
        } else if (chevron && onClick != null) {
            Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = colors.inkFaint, modifier = Modifier.size(20.dp))
        }
    }
}

@Composable
fun SwitchRow(
    title: String,
    checked: Boolean,
    onChange: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    icon: ImageVector? = null,
    enabled: Boolean = true,
) {
    val colors = Orrery.colors
    SettingsRow(
        title = title,
        subtitle = subtitle,
        icon = icon,
        enabled = enabled,
        modifier = modifier.semantics { toggleableState = if (checked) ToggleableState.On else ToggleableState.Off },
        onClick = { onChange(!checked) },
        trailing = {
            Switch(
                checked = checked,
                onCheckedChange = null,
                enabled = enabled,
                colors = SwitchDefaults.colors(
                    checkedThumbColor = colors.onAccent,
                    checkedTrackColor = colors.accent,
                    uncheckedThumbColor = colors.inkMuted,
                    uncheckedTrackColor = colors.raised,
                    uncheckedBorderColor = colors.lineStrong,
                ),
            )
        },
    )
}

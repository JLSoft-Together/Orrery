package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CheckboxDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryCheckRow(
    label: String,
    checked: Boolean,
    onChange: ((Boolean) -> Unit)?,
    modifier: Modifier = Modifier,
    badge: ImageVector? = null,
    badgeDescription: String? = null,
) {
    val colors = Orrery.colors
    val toggle = if (onChange != null) {
        Modifier.toggleable(value = checked, role = Role.Checkbox, onValueChange = onChange)
    } else {
        Modifier
    }
    Row(
        modifier = modifier.fillMaxWidth().then(toggle).defaultMinSize(minHeight = Orrery.shape.touch),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Checkbox(
            checked = checked,
            onCheckedChange = null,
            enabled = onChange != null,
            colors = CheckboxDefaults.colors(
                checkedColor = colors.accent,
                uncheckedColor = colors.lineStrong,
                checkmarkColor = colors.onAccent,
                disabledCheckedColor = colors.accent.copy(alpha = 0.5f),
                disabledUncheckedColor = colors.line,
            ),
        )
        Text(
            text = label,
            style = Orrery.type.body.copy(
                color = if (checked) colors.inkFaint else colors.ink,
                textDecoration = if (checked) TextDecoration.LineThrough else TextDecoration.None,
            ),
            modifier = Modifier.weight(1f).padding(start = 8.dp),
        )
        if (badge != null) {
            Icon(
                imageVector = badge,
                contentDescription = badgeDescription,
                tint = colors.inkFaint,
                modifier = Modifier.padding(start = 8.dp, end = 8.dp).size(16.dp),
            )
        }
    }
}

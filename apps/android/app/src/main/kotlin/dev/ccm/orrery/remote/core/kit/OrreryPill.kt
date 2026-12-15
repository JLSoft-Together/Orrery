package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryPill(
    label: String,
    onClick: () -> Unit,
    onHide: () -> Unit,
    hideDescription: String,
    modifier: Modifier = Modifier,
) {
    val colors = Orrery.colors
    Row(
        modifier = modifier.clip(CircleShape).background(colors.ink),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            Modifier
                .defaultMinSize(minHeight = 48.dp)
                .clickable(role = Role.Button, onClick = onClick)
                .padding(start = 16.dp, end = 8.dp)
                .testTag("pill-open"),
            contentAlignment = Alignment.Center,
        ) {
            Text(text = label, style = Orrery.type.button.copy(color = colors.surface))
        }
        Box(
            Modifier
                .size(48.dp)
                .clickable(role = Role.Button, onClick = onHide)
                .testTag("pill-hide"),
            contentAlignment = Alignment.Center,
        ) {
            Icon(Icons.Rounded.Close, contentDescription = hideDescription, modifier = Modifier.size(18.dp), tint = colors.surface)
        }
    }
}

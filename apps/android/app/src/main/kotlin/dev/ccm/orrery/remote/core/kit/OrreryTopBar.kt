package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryTopBar(
    title: String,
    modifier: Modifier = Modifier,
    subtitle: String? = null,
    onBack: (() -> Unit)? = null,
    backDescription: String = "",
    actions: @Composable RowScope.() -> Unit = {},
) {
    Row(
        modifier = modifier
            .fillMaxWidth()
            .background(Orrery.colors.canvas)
            .statusBarsPadding()
            .defaultMinSize(minHeight = 56.dp)
            .padding(horizontal = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (onBack != null) {
            OrreryIconButton(icon = Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = backDescription, onClick = onBack)
        } else {
            Spacer(Modifier.width(12.dp))
        }
        Box(Modifier.weight(1f)) {
            Column {
                Text(text = title, style = Orrery.type.title, maxLines = 1, overflow = TextOverflow.Ellipsis)
                if (subtitle != null) Text(text = subtitle, style = Orrery.type.caption, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
        actions()
    }
}

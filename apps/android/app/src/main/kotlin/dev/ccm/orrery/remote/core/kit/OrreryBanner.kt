package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material.icons.outlined.Info
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.WarningAmber
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryBanner(
    tone: NoticeTone,
    message: String,
    modifier: Modifier = Modifier,
    title: String? = null,
    dismissDescription: String? = null,
    onDismiss: (() -> Unit)? = null,
    action: (@Composable () -> Unit)? = null,
) {
    val colors = Orrery.colors
    val tint = when (tone) {
        NoticeTone.Error -> colors.error
        NoticeTone.Warning -> colors.waiting
        NoticeTone.Info -> colors.info
    }
    val glyph = when (tone) {
        NoticeTone.Error -> Icons.Outlined.ErrorOutline
        NoticeTone.Warning -> Icons.Rounded.WarningAmber
        NoticeTone.Info -> Icons.Outlined.Info
    }
    val radius = Orrery.shape.card
    val form = remember(radius) { RoundedCornerShape(radius) }
    Row(
        modifier = modifier
            .fillMaxWidth()
            .background(tint.copy(alpha = 0.1f), form)
            .border(Orrery.shape.hairline, tint.copy(alpha = 0.38f), form)
            .padding(start = 12.dp, top = 10.dp, bottom = 10.dp, end = if (onDismiss != null) 4.dp else 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(glyph, contentDescription = null, modifier = Modifier.size(20.dp), tint = tint)
        Spacer(Modifier.width(10.dp))
        Column(Modifier.weight(1f)) {
            if (title != null) Text(text = title, style = Orrery.type.bodyStrong)
            Text(text = message, style = if (title == null) Orrery.type.body else Orrery.type.caption)
        }
        if (action != null) action()
        if (onDismiss != null) {
            OrreryIconButton(icon = Icons.Rounded.Close, contentDescription = dismissDescription.orEmpty(), onClick = onDismiss)
        }
    }
}

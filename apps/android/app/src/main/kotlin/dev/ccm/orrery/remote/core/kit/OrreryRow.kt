package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryRow(title: String, detail: String?, modifier: Modifier = Modifier, onClick: (() -> Unit)? = null) {
    val colors = Orrery.colors
    val shape = RoundedCornerShape(Orrery.shape.card)
    Column(
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = Orrery.shape.touch)
            .background(colors.surface, shape)
            .border(width = Orrery.shape.hairline, color = colors.line, shape = shape)
            .then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier)
            .padding(horizontal = Orrery.shape.pad, vertical = Orrery.shape.gap),
    ) {
        Text(text = title, color = colors.ink, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
        if (detail != null) Text(text = detail, color = colors.inkMuted, fontSize = 13.sp)
    }
}

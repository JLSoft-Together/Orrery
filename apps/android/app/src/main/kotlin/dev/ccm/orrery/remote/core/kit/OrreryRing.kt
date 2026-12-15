package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.core.theme.Orrery

const val RING_WARN_PCT = 80

@Composable
fun OrreryRing(pct: Int, description: String, modifier: Modifier = Modifier, size: Dp = 30.dp) {
    val colors = Orrery.colors
    val warn = pct >= RING_WARN_PCT
    val track = colors.lineStrong
    val arc = if (warn) colors.waiting else colors.inkMuted
    Box(modifier.size(size).semantics { contentDescription = description }, contentAlignment = Alignment.Center) {
        Canvas(Modifier.size(size)) {
            val stroke = this.size.width * 0.087f
            val inset = stroke / 2
            val box = Size(this.size.width - stroke, this.size.height - stroke)
            drawArc(track, 0f, 360f, false, Offset(inset, inset), box, style = Stroke(stroke))
            drawArc(arc, -90f, 360f * pct.coerceIn(0, 100) / 100f, false, Offset(inset, inset), box, style = Stroke(stroke, cap = StrokeCap.Round))
        }
        Text(text = "$pct", style = Orrery.type.caption.copy(fontSize = 10.5.sp, color = if (warn) colors.waiting else colors.ink))
    }
}

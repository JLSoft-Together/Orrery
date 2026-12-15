package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrbitMark(modifier: Modifier = Modifier, size: Dp = 96.dp) {
    val colors = Orrery.colors
    Canvas(modifier.size(size)) {
        val s = this.size.width / 96f
        val center = Offset(this.size.width / 2f, this.size.height / 2f)
        val stroke = Stroke(width = 3f * s)
        drawCircle(colors.accent.copy(alpha = 0.28f), radius = 34f * s, center = center, style = stroke)
        drawCircle(colors.accent.copy(alpha = 0.55f), radius = 23f * s, center = center, style = stroke)
        drawCircle(colors.accent, radius = 14f * s, center = center, style = stroke)
        drawCircle(colors.accent, radius = 6f * s, center = center)
        drawCircle(colors.agentCodex, radius = 6f * s, center = center + Offset(0f, -34f * s))
        drawCircle(colors.agentShell, radius = 4.5f * s, center = center + Offset(34f * s * 0.94f, -34f * s * 0.34f))
    }
}

package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.kit.agentColor
import dev.ccm.orrery.remote.core.kit.agentLabel

@Composable
fun ChatGlyph(agent: String?, modifier: Modifier = Modifier, size: Dp = 22.dp, avatar: Boolean = false) {
    val color = agentColor(agent)
    val mark = if (avatar) size * 0.48f else size * 0.82f
    val label = agentLabel(agent)
    Box(
        modifier = modifier
            .size(size)
            .semantics { contentDescription = label }
            .then(if (avatar) Modifier.background(color.copy(alpha = 0.13f), CircleShape) else Modifier),
        contentAlignment = Alignment.Center,
    ) {
        Canvas(Modifier.size(mark)) { drawGlyph(agent, color) }
    }
}

private fun DrawScope.drawGlyph(agent: String?, color: Color) {
    val k = size.width / 24f
    val stroke = Stroke(width = 2.2f * k, cap = StrokeCap.Round, join = StrokeJoin.Round)
    fun p(x: Float, y: Float) = Offset(x * k, y * k)
    when (agent) {
        "claude" -> {
            drawLine(color, p(12f, 3.5f), p(12f, 20.5f), stroke.width, StrokeCap.Round)
            drawLine(color, p(3.5f, 12f), p(20.5f, 12f), stroke.width, StrokeCap.Round)
            drawLine(color, p(6f, 6f), p(18f, 18f), stroke.width, StrokeCap.Round)
            drawLine(color, p(18f, 6f), p(6f, 18f), stroke.width, StrokeCap.Round)
        }
        "codex" -> {
            val path = Path().apply {
                moveTo(9 * k, 6 * k)
                lineTo(4 * k, 12 * k)
                lineTo(9 * k, 18 * k)
                moveTo(15 * k, 6 * k)
                lineTo(20 * k, 12 * k)
                lineTo(15 * k, 18 * k)
            }
            drawPath(path, color, style = stroke)
        }
        else -> {
            val path = Path().apply {
                moveTo(5 * k, 7 * k)
                lineTo(10 * k, 12 * k)
                lineTo(5 * k, 17 * k)
                moveTo(12.5f * k, 17.5f * k)
                lineTo(19 * k, 17.5f * k)
            }
            drawPath(path, color, style = stroke)
        }
    }
}

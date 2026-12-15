package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryProgressBar(fraction: Float, color: Color, modifier: Modifier = Modifier, height: Dp = 5.dp) {
    val motion = Orrery.motion
    val animated by animateFloatAsState(fraction.coerceIn(0f, 1f), motion.base(), label = "progress")
    val form = RoundedCornerShape(height / 2)
    Box(modifier.fillMaxWidth().height(height).clip(form).background(Orrery.colors.raised)) {
        Box(Modifier.fillMaxHeight().fillMaxWidth(animated).background(color))
    }
}

@Composable
fun OrreryTrackBar(
    startFraction: Float,
    widthFraction: Float,
    color: Color,
    modifier: Modifier = Modifier,
    height: Dp = 8.dp,
    minWidth: Dp = 4.dp,
) {
    val form = RoundedCornerShape(height / 2)
    BoxWithConstraints(modifier.fillMaxWidth().height(height).clip(form).background(Orrery.colors.line)) {
        val track = maxWidth
        val barWidth = (track * widthFraction.coerceIn(0f, 1f)).coerceIn(minWidth, track)
        val left = (track * startFraction.coerceIn(0f, 1f)).coerceAtMost(track - barWidth)
        Box(Modifier.offset(x = left).width(barWidth).fillMaxHeight().clip(form).background(color))
    }
}

@Composable
fun OrreryDivider(modifier: Modifier = Modifier) {
    HorizontalDivider(modifier = modifier, thickness = Orrery.shape.hairline, color = Orrery.colors.line)
}

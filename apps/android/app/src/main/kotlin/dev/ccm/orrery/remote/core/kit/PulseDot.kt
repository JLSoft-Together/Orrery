package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun PulseDot(color: Color, modifier: Modifier = Modifier, size: Dp = 8.dp) {
    val motion = Orrery.motion
    val phase: State<Float> = if (motion.reduced) {
        remember { mutableFloatStateOf(0f) }
    } else {
        rememberInfiniteTransition(label = "pulse").animateFloat(
            initialValue = 0f,
            targetValue = 1f,
            animationSpec = infiniteRepeatable(tween(motion.pulseMs, easing = FastOutSlowInEasing), RepeatMode.Reverse),
            label = "pulse",
        )
    }
    Canvas(
        modifier = modifier
            .size(14.dp)
            .graphicsLayer {
                val t = phase.value
                alpha = 1f - 0.65f * t
                val s = 1f - 0.3f * t
                scaleX = s
                scaleY = s
            },
    ) {
        drawCircle(color = color, radius = size.toPx() / 2f)
    }
}

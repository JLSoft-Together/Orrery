package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.State
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

private val StaticPhase: State<Float> = mutableFloatStateOf(0f)

val LocalShimmerPhase = compositionLocalOf { StaticPhase }

private const val BandFraction = 0.5f

@Composable
fun ShimmerHost(modifier: Modifier = Modifier, enabled: Boolean = true, content: @Composable () -> Unit) {
    val motion = Orrery.motion
    val phase: State<Float> = if (enabled && !motion.reduced) {
        rememberInfiniteTransition(label = "shimmer").animateFloat(
            initialValue = 0f,
            targetValue = 1f,
            animationSpec = infiniteRepeatable(tween(motion.shimmerMs, easing = LinearEasing), RepeatMode.Restart),
            label = "shimmer",
        )
    } else {
        StaticPhase
    }
    CompositionLocalProvider(LocalShimmerPhase provides phase) {
        Box(modifier.clearAndSetSemantics { }) { content() }
    }
}

@Composable
fun SkeletonBlock(
    modifier: Modifier = Modifier,
    width: Dp? = null,
    height: Dp? = null,
    radius: Dp = 8.dp,
) {
    val colors = Orrery.colors
    val phase = LocalShimmerPhase.current
    val base = remember(colors) { colors.line.compositeOver(colors.raised) }
    val glint = remember(colors) { colors.surface.copy(alpha = 0.55f) }
    var sized = modifier
    if (width != null) sized = sized.width(width)
    if (height != null) sized = sized.height(height)
    Box(
        sized.drawWithCache {
            val corner = radius.toPx().coerceAtMost(size.minDimension / 2f)
            val path = Path().apply {
                addRoundRect(RoundRect(0f, 0f, size.width, size.height, CornerRadius(corner)))
            }
            val band = size.width * BandFraction
            val brush = Brush.horizontalGradient(listOf(glint.copy(alpha = 0f), glint, glint.copy(alpha = 0f)), 0f, band)
            val bandSize = Size(band, size.height)
            onDrawBehind {
                drawPath(path, base)
                val t = phase.value
                if (t > 0f) {
                    clipPath(path) {
                        translate(left = -band + (size.width + band) * t) {
                            drawRect(brush, topLeft = Offset.Zero, size = bandSize)
                        }
                    }
                }
            }
        },
    )
}

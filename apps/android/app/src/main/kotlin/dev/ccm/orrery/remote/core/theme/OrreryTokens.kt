package dev.ccm.orrery.remote.core.theme

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.SpringSpec
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.runtime.Immutable
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

@Immutable
data class OrreryShape(
    val card: Dp = 10.dp,
    val control: Dp = 8.dp,
    val inner: Dp = 6.dp,
    val sheet: Dp = 14.dp,
    val pill: Dp = 999.dp,
    val touch: Dp = 44.dp,
    val gap: Dp = 8.dp,
    val pad: Dp = 16.dp,
    val hairline: Dp = 1.dp,
)

@Immutable
data class OrrerySpacing(
    val xxs: Dp = 2.dp,
    val xs: Dp = 4.dp,
    val sm: Dp = 8.dp,
    val md: Dp = 12.dp,
    val lg: Dp = 16.dp,
    val xl: Dp = 20.dp,
    val xxl: Dp = 32.dp,
)

@Immutable
data class OrreryMotion(
    val fastMs: Int = 150,
    val baseMs: Int = 220,
    val slowMs: Int = 300,
    val popMs: Int = 210,
    val pulseMs: Int = 1200,
    val lockInMs: Int = 250,
    val shakeMs: Int = 240,
    val pressMs: Int = 90,
    val shimmerMs: Int = 1200,
    val out: CubicBezierEasing = CubicBezierEasing(0.215f, 0.61f, 0.355f, 1f),
    val inCurve: CubicBezierEasing = CubicBezierEasing(0.55f, 0.055f, 0.675f, 0.19f),
    val spring: CubicBezierEasing = CubicBezierEasing(0.3f, 1.25f, 0.5f, 1f),
    val reduced: Boolean = false,
) {
    fun ms(value: Int): Int = if (reduced) 0 else value

    fun <T> fast(): FiniteAnimationSpec<T> = tween(ms(fastMs), easing = out)

    fun <T> base(): FiniteAnimationSpec<T> = tween(ms(baseMs), easing = out)

    fun <T> slow(): FiniteAnimationSpec<T> = tween(ms(slowMs), easing = out)

    fun <T> press(): FiniteAnimationSpec<T> = tween(ms(pressMs), easing = out)

    fun <T> exit(): FiniteAnimationSpec<T> = tween(ms(popMs), easing = inCurve)

    fun <T> pop(): SpringSpec<T> = spring(dampingRatio = Spring.DampingRatioLowBouncy, stiffness = Spring.StiffnessMediumLow)

    fun <T> settle(): SpringSpec<T> = spring(dampingRatio = Spring.DampingRatioNoBouncy, stiffness = Spring.StiffnessMedium)
}

enum class ThemeChoice { System, Light, Dark }

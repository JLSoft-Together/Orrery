package dev.ccm.orrery.remote.core.theme

import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.runtime.Immutable
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

@Immutable
data class OrreryShape(
    val card: Dp = 10.dp,
    val control: Dp = 8.dp,
    val inner: Dp = 6.dp,
    val touch: Dp = 44.dp,
    val gap: Dp = 8.dp,
    val pad: Dp = 16.dp,
    val hairline: Dp = 1.dp,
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
    val out: CubicBezierEasing = CubicBezierEasing(0.215f, 0.61f, 0.355f, 1f),
    val inCurve: CubicBezierEasing = CubicBezierEasing(0.55f, 0.055f, 0.675f, 0.19f),
    val spring: CubicBezierEasing = CubicBezierEasing(0.3f, 1.25f, 0.5f, 1f),
)

enum class ThemeChoice { System, Light, Dark }

package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.keyframes
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun Modifier.shake(trigger: Int): Modifier {
    val motion = Orrery.motion
    val offset = remember { Animatable(0f) }
    val haptic = LocalHapticFeedback.current
    val last = remember { intArrayOf(trigger) }
    LaunchedEffect(trigger) {
        if (last[0] == trigger) return@LaunchedEffect
        last[0] = trigger
        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
        if (motion.reduced) return@LaunchedEffect
        offset.snapTo(0f)
        offset.animateTo(
            0f,
            keyframes {
                durationMillis = motion.shakeMs
                -6f at 40
                6f at 120
                -4f at 200
                0f at motion.shakeMs
            },
        )
    }
    return graphicsLayer { translationX = offset.value * density }
}

@Composable
fun FadeIn(modifier: Modifier = Modifier, content: @Composable () -> Unit) {
    val motion = Orrery.motion
    val alpha = remember { Animatable(if (motion.reduced) 1f else 0f) }
    LaunchedEffect(Unit) { alpha.animateTo(1f, motion.base()) }
    Box(modifier.graphicsLayer { this.alpha = alpha.value }) { content() }
}

@Composable
fun Modifier.quietSize(alignment: Alignment = Alignment.TopCenter): Modifier {
    val motion = Orrery.motion
    return if (motion.reduced) this else animateContentSize(animationSpec = motion.base(), alignment = alignment)
}

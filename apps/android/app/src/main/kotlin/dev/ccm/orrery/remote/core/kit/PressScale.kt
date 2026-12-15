package dev.ccm.orrery.remote.core.kit

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun Modifier.pressScale(source: InteractionSource, pressedScale: Float, enabled: Boolean = true): Modifier {
    val pressed by source.collectIsPressedAsState()
    val motion = Orrery.motion
    val target = if (pressed && enabled && !motion.reduced) pressedScale else 1f
    val value by animateFloatAsState(target, motion.press(), label = "press")
    return graphicsLayer {
        scaleX = value
        scaleY = value
    }
}

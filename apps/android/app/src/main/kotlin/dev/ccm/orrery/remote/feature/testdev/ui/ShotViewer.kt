package dev.ccm.orrery.remote.feature.testdev.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.testdev.domain.TestShot

const val SHOT_MAX_SCALE = 5f

@Composable
fun ShotViewer(title: String, shot: TestShot, onClose: () -> Unit, modifier: Modifier = Modifier) {
    val bitmap = remember(shot) { decodeShot(shot) }
    var scale by remember { mutableFloatStateOf(1f) }
    var offset by remember { mutableStateOf(Offset.Zero) }
    val state = rememberTransformableState { zoom, pan, _ ->
        scale = (scale * zoom).coerceIn(1f, SHOT_MAX_SCALE)
        offset = if (scale <= 1f) Offset.Zero else offset + pan
    }
    Column(modifier.fillMaxSize().background(Orrery.colors.canvas).testTag("qd-shot-viewer")) {
        OrreryTopBar(title = title, onBack = onClose, backDescription = stringResource(R.string.back))
        Box(Modifier.fillMaxSize().transformable(state), contentAlignment = Alignment.Center) {
            if (bitmap != null) {
                Image(
                    bitmap,
                    contentDescription = title,
                    contentScale = ContentScale.Fit,
                    modifier = Modifier.fillMaxSize().graphicsLayer { scaleX = scale; scaleY = scale; translationX = offset.x; translationY = offset.y },
                )
            }
        }
    }
}

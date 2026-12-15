package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalZoom

class SurfaceZoom(initial: Float?) {
    var user by mutableStateOf(initial)
    var touched = false
    var pinching by mutableStateOf(false)
    var fit = 12f
    var font = 12f
}

@Composable
fun TerminalSurface(
    view: TerminalViewState,
    deskCols: Int,
    paneKey: String,
    savedFont: Float?,
    onFontSaved: (Float?) -> Unit,
    modifier: Modifier = Modifier,
    overlay: (@Composable () -> Unit)? = null,
) {
    val typeface = rememberTerminalTypeface()
    val ratio = remember(typeface) { TerminalFonts.advanceRatio(typeface) }
    val zoom = remember(paneKey) { SurfaceZoom(savedFont) }
    LaunchedEffect(zoom, savedFont) { if (!zoom.touched) zoom.user = savedFont }
    val save by rememberUpdatedState(onFontSaved)
    val density = LocalDensity.current.density
    val colors = Orrery.colors
    BoxWithConstraints(modifier.clipToBounds().background(colors.well).testTag("term-zoom")) {
        val widthDp = maxWidth.value
        val fit = remember(deskCols, widthDp, ratio) { TerminalZoom.fitFont(deskCols, widthDp) { it * ratio } }
        val font = TerminalZoom.effective(zoom.user, fit)
        zoom.fit = fit
        zoom.font = font
        val contentWidth = deskCols * font * ratio + TerminalZoom.PAD_H * 2
        val wide = contentWidth > widthDp + 0.5f
        val hscroll = rememberScrollState()
        val gestures = Modifier.pointerInput(zoom, density) { zoomGestures(zoom, density) { save(it) } }
        Box(Modifier.fillMaxSize().then(gestures)) {
            val inner = Modifier
                .fillMaxSize()
                .padding(horizontal = TerminalZoom.PAD_H.dp, vertical = TerminalZoom.PAD_V.dp)
            val laid = if (wide) {
                Modifier.fillMaxHeight().horizontalScroll(hscroll, enabled = !zoom.pinching).testTag("term-hscroll")
            } else {
                Modifier.fillMaxSize()
            }
            Box(laid) {
                Box(if (wide) Modifier.requiredWidth(contentWidth.dp).fillMaxHeight() else Modifier.fillMaxSize()) {
                    TerminalView(
                        state = view,
                        typeface = typeface,
                        background = colors.well,
                        foreground = colors.wellInk,
                        cursor = colors.wellInk,
                        modifier = inner.testTag("terminal"),
                        textSizePx = font * density,
                    )
                }
            }
        }
        if (overlay != null) overlay()
    }
}

private suspend fun androidx.compose.ui.input.pointer.PointerInputScope.zoomGestures(zoom: SurfaceZoom, density: Float, onSave: (Float?) -> Unit) {
    var lastTapAt = -1L
    var lastTapPos = Offset.Zero
    awaitEachGesture {
        val down = awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
        val start = down.position
        val startTime = down.uptimeMillis
        var multi = false
        var baseFont = zoom.font
        var baseSpan = 0f
        var upTime = -1L
        var upPos = start
        while (true) {
            val event = awaitPointerEvent(PointerEventPass.Initial)
            val pressed = event.changes.filter { it.pressed }
            if (pressed.size >= 2) {
                val span = (pressed[0].position - pressed[1].position).getDistance()
                if (!zoom.pinching) {
                    multi = true
                    lastTapAt = -1L
                    zoom.pinching = true
                    baseFont = zoom.font
                    baseSpan = span
                } else {
                    val next = TerminalZoom.pinch(baseFont, baseSpan, span, zoom.fit)
                    if (kotlin.math.abs(next - zoom.font) >= 0.05f) {
                        zoom.touched = true
                        zoom.user = next
                    }
                }
                event.changes.forEach { it.consume() }
            } else if (zoom.pinching) {
                zoom.pinching = false
                onSave(TerminalZoom.toSave(zoom.user, zoom.fit))
            }
            if (pressed.isEmpty()) {
                val change = event.changes.firstOrNull()
                upTime = change?.uptimeMillis ?: startTime
                upPos = change?.position ?: start
                break
            }
        }
        if (multi) return@awaitEachGesture
        val tap = (upPos - start).getDistance() < 18f * density && upTime - startTime < 250
        if (!tap) {
            lastTapAt = -1L
            return@awaitEachGesture
        }
        if (lastTapAt >= 0 && upTime - lastTapAt < 300 && (upPos - lastTapPos).getDistance() < 40f * density) {
            lastTapAt = -1L
            if (zoom.user != null) {
                zoom.touched = true
                zoom.user = null
                onSave(null)
            }
            return@awaitEachGesture
        }
        lastTapAt = upTime
        lastTapPos = upPos
    }
}

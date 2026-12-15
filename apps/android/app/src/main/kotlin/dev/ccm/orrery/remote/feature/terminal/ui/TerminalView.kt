package dev.ccm.orrery.remote.feature.terminal.ui

import android.graphics.Typeface
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.Orientation
import androidx.compose.foundation.gestures.rememberScrollableState
import androidx.compose.foundation.gestures.scrollable
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.layer.drawLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalGraphicsContext
import androidx.compose.ui.unit.IntSize
import dev.ccm.orrery.remote.feature.terminal.engine.RowCells
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalColors
import kotlin.math.ceil
import kotlin.math.floor

@Composable
fun TerminalView(
    state: TerminalViewState,
    typeface: Typeface,
    background: Color,
    foreground: Color,
    cursor: Color,
    modifier: Modifier = Modifier,
    textSizePx: Float = 0f,
    onFrameDrawn: (drawNanos: Long, rowsRecorded: Int) -> Unit = { _, _ -> },
) {
    val graphics = LocalGraphicsContext.current
    val cache = remember(graphics) { RowLayerCache(graphics) }
    DisposableEffect(cache) { onDispose { cache.clear() } }
    val colors = remember(background, foreground, cursor) {
        TerminalColors(foreground.toArgb(), background.toArgb(), cursor.toArgb())
    }
    val scroll = rememberScrollableState { delta -> state.scrollBy(delta) }
    Canvas(modifier.clipToBounds().scrollable(scroll, Orientation.Vertical)) {
        state.tick.intValue
        val start = System.nanoTime()
        drawRect(background)
        val painter = state.painterFor(typeface, size.width, colors, textSizePx)
        cache.beginFrame()
        drawIntoCanvas { cache.layered = it.nativeCanvas.isHardwareAccelerated }
        drawTerminal(state, painter, cache, cursor)
        val visible = ceil(size.height / painter.cellHeight).toInt() + 2
        cache.endFrame(visible * 2)
        onFrameDrawn(System.nanoTime() - start, cache.recordedThisFrame)
    }
}

private fun DrawScope.drawTerminal(state: TerminalViewState, painter: RowPainter, cache: RowLayerCache, cursor: Color) {
    val frame = state.frame
    val ch = painter.cellHeight
    state.viewportHeight = size.height
    state.cellHeight = ch
    state.followOutput(ch)
    val screenTop = size.height - frame.rows * ch + state.scrollPx
    val firstRow = maxOf(-frame.transcriptRows, floor(-screenTop / ch).toInt())
    val lastRow = minOf(frame.rows - 1, ceil((size.height - screenTop) / ch).toInt())
    val rowSize = IntSize(size.width.toInt(), ch.toInt())
    val key = System.identityHashCode(painter).toLong() shl 1 or if (frame.reverseVideo) 1L else 0L
    val historyEnd = minOf(0, lastRow + 1)
    val history = state.historyRows(firstRow, historyEnd)
    history.forEachIndexed { i, row -> drawRowAt(cache, row, rowSize, key, painter, frame.reverseVideo, screenTop + (historyEnd - history.size + i) * ch) }
    for (r in maxOf(0, firstRow)..lastRow) drawRowAt(cache, frame.screen[r], rowSize, key, painter, frame.reverseVideo, screenTop + r * ch)
    if (frame.cursorVisible && frame.cursorRow in firstRow..lastRow) {
        val y = screenTop + frame.cursorRow * ch
        drawIntoCanvas { painter.drawCursor(it.nativeCanvas, frame.cursorCol, y, cursor.copy(alpha = 0.55f).toArgb()) }
    }
}

private fun DrawScope.drawRowAt(cache: RowLayerCache, row: RowCells, size: IntSize, key: Long, painter: RowPainter, reverse: Boolean, top: Float) {
    if (!cache.layered) {
        drawIntoCanvas { painter.drawRow(it.nativeCanvas, row, top, reverse) }
        return
    }
    val layer = with(cache) { layerFor(row, size, key, painter, reverse) }
    translate(top = top) { drawLayer(layer) }
}

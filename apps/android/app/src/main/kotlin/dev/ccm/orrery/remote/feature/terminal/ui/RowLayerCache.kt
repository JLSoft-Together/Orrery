package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.ui.graphics.GraphicsContext
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.layer.GraphicsLayer
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.unit.IntSize
import dev.ccm.orrery.remote.feature.terminal.engine.RowCells
import java.util.IdentityHashMap

class RowLayerCache(private val graphics: GraphicsContext) {
    private class Entry(val layer: GraphicsLayer, var version: Int, var key: Long, var frame: Long)

    private val entries = IdentityHashMap<RowCells, Entry>()
    private var frame = 0L
    var recordedThisFrame = 0
        private set

    var layered = true

    fun beginFrame() {
        frame++
        recordedThisFrame = 0
    }

    fun DrawScope.layerFor(row: RowCells, size: IntSize, key: Long, painter: RowPainter, reverseVideo: Boolean): GraphicsLayer {
        val existing = entries[row]
        val entry = existing ?: Entry(graphics.createGraphicsLayer(), -1, 0L, frame).also { entries[row] = it }
        entry.frame = frame
        if (entry.version != row.version || entry.key != key || entry.layer.size != size) {
            entry.layer.record(size) {
                drawIntoCanvas { painter.drawRow(it.nativeCanvas, row, 0f, reverseVideo) }
            }
            entry.version = row.version
            entry.key = key
            recordedThisFrame++
        }
        return entry.layer
    }

    fun endFrame(keep: Int) {
        if (entries.size <= keep) return
        val it = entries.entries.iterator()
        while (it.hasNext()) {
            val e = it.next().value
            if (e.frame != frame) {
                graphics.releaseGraphicsLayer(e.layer)
                it.remove()
            }
        }
    }

    fun clear() {
        for (e in entries.values) graphics.releaseGraphicsLayer(e.layer)
        entries.clear()
    }
}

package dev.ccm.orrery.remote.feature.terminal.ui

import android.graphics.Typeface
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.mutableIntStateOf
import dev.ccm.orrery.remote.feature.terminal.engine.FrozenRow
import dev.ccm.orrery.remote.feature.terminal.engine.RowCells
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalColors
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalFrame

class TerminalViewState(frame: TerminalFrame, private var history: (Int, Int) -> List<FrozenRow>) {
    var frame: TerminalFrame = frame
        private set
    val tick: MutableIntState = mutableIntStateOf(0)
    var scrollPx: Float = 0f
        private set
    internal var viewportHeight = 0f
    internal var cellHeight = 0f
    private var lastScrollCounter = frame.scrollCounter
    private var painter: RowPainter? = null
    private var painterWidth = -1f
    private var painterColumns = -1
    private var painterColors: TerminalColors? = null
    private var painterTypeface: Typeface? = null

    fun replace(next: TerminalFrame, nextHistory: (Int, Int) -> List<FrozenRow>) {
        frame = next
        history = nextHistory
        lastScrollCounter = next.scrollCounter
        scrollPx = 0f
        invalidate()
    }

    fun show(next: TerminalFrame) {
        frame = next
        invalidate()
    }

    fun invalidate() {
        tick.intValue++
    }

    fun scrollBy(deltaPx: Float): Float {
        if (cellHeight <= 0f) return 0f
        val maxPx = maxOf(0f, frame.transcriptRows * cellHeight + frame.rows * cellHeight - viewportHeight)
        val next = (scrollPx + deltaPx).coerceIn(0f, maxPx)
        val consumed = next - scrollPx
        if (consumed != 0f) {
            scrollPx = next
            invalidate()
        }
        return consumed
    }

    fun scrollToBottom() {
        scrollPx = 0f
        invalidate()
    }

    internal fun historyRows(first: Int, endExclusive: Int): List<RowCells> =
        if (first < endExclusive) history(first, endExclusive) else emptyList()

    internal fun followOutput(cellHeightPx: Float) {
        val delta = frame.scrollCounter - lastScrollCounter
        lastScrollCounter = frame.scrollCounter
        if (scrollPx > 0f && delta > 0 && !frame.alternate) {
            val maxPx = maxOf(0f, frame.transcriptRows * cellHeightPx + frame.rows * cellHeightPx - viewportHeight)
            scrollPx = minOf(scrollPx + delta * cellHeightPx, maxPx)
        }
    }

    internal fun painterFor(typeface: Typeface, widthPx: Float, colors: TerminalColors, textSizePx: Float = 0f): RowPainter {
        val current = painter
        val keyWidth = if (textSizePx > 0f) -textSizePx else widthPx
        if (current != null && painterWidth == keyWidth && painterColumns == frame.columns && painterColors === colors && painterTypeface === typeface) return current
        val size = if (textSizePx > 0f) textSizePx else RowPainter.fitTextSize(typeface, widthPx, frame.columns)
        return RowPainter(typeface, size, colors).also {
            painter = it
            painterWidth = keyWidth
            painterColumns = frame.columns
            painterColors = colors
            painterTypeface = typeface
        }
    }
}

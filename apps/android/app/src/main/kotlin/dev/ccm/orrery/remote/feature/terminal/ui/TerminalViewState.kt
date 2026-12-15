package dev.ccm.orrery.remote.feature.terminal.ui

import android.graphics.Typeface
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.mutableIntStateOf
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalColors
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalEmulator

class TerminalViewState(emulator: TerminalEmulator) {
    var emulator: TerminalEmulator = emulator
        private set
    val tick: MutableIntState = mutableIntStateOf(0)
    var scrollPx: Float = 0f
        private set
    internal var viewportHeight = 0f
    internal var cellHeight = 0f
    private var lastScrollCounter = emulator.scrollCounter
    private var painter: RowPainter? = null
    private var painterWidth = -1f
    private var painterColumns = -1
    private var painterColors: TerminalColors? = null

    fun replace(next: TerminalEmulator) {
        emulator = next
        lastScrollCounter = next.scrollCounter
        scrollPx = 0f
        invalidate()
    }

    fun invalidate() {
        tick.intValue++
    }

    fun scrollBy(deltaPx: Float): Float {
        if (cellHeight <= 0f) return 0f
        val transcript = emulator.screen.activeTranscriptRows
        val screenPx = emulator.rows * cellHeight
        val maxPx = maxOf(0f, transcript * cellHeight + screenPx - viewportHeight)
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

    internal fun followOutput(cellHeightPx: Float) {
        val delta = emulator.scrollCounter - lastScrollCounter
        lastScrollCounter = emulator.scrollCounter
        if (scrollPx > 0f && delta > 0 && !emulator.isAlternateBufferActive) {
            val transcript = emulator.screen.activeTranscriptRows
            val maxPx = maxOf(0f, transcript * cellHeightPx + emulator.rows * cellHeightPx - viewportHeight)
            scrollPx = minOf(scrollPx + delta * cellHeightPx, maxPx)
        }
    }

    internal fun painterFor(typeface: Typeface, widthPx: Float, colors: TerminalColors): RowPainter {
        val current = painter
        if (current != null && painterWidth == widthPx && painterColumns == emulator.columns && painterColors === colors) return current
        val size = RowPainter.fitTextSize(typeface, widthPx, emulator.columns)
        return RowPainter(typeface, size, colors).also {
            painter = it
            painterWidth = widthPx
            painterColumns = emulator.columns
            painterColors = colors
        }
    }
}

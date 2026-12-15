package dev.ccm.orrery.remote.feature.terminal.ui

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalColors
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalRow
import dev.ccm.orrery.remote.feature.terminal.engine.TextStyle
import dev.ccm.orrery.remote.feature.terminal.engine.WcWidth
import kotlin.math.ceil

class RowPainter(typeface: Typeface, textSizePx: Float, val colors: TerminalColors) {
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        this.typeface = typeface
        textSize = textSizePx
    }
    private val fillPaint = Paint()
    private val glyphWidths = HashMap<Int, Float>()
    val cellWidth: Float = textPaint.measureText("M")
    val cellHeight: Float
    private val baseline: Float

    init {
        val fm = textPaint.fontMetrics
        cellHeight = ceil(fm.descent - fm.ascent)
        baseline = -fm.ascent
    }

    fun drawRow(canvas: Canvas, row: TerminalRow, y: Float, reverseVideo: Boolean = false) {
        val text = row.text
        val used = row.spaceUsed
        val styles = row.styles
        var col = 0
        var i = 0
        var runCol = 0
        var runIdx = 0
        var runStyle = styles[0]
        var runIsolated = false
        while (i < used) {
            val c = text[i]
            val len = if (Character.isHighSurrogate(c) && i + 1 < used) 2 else 1
            val cp = if (len == 2) Character.toCodePoint(c, text[i + 1]) else c.code
            val w = WcWidth.width(cp)
            if (w > 0 && col < styles.size) {
                val st = styles[col]
                val isolate = w == 2 || needsIsolation(cp)
                if (col > runCol && (st != runStyle || isolate || runIsolated)) {
                    drawRun(canvas, text, runIdx, i, runCol, col - runCol, runStyle, y, runIsolated, reverseVideo)
                    runCol = col
                    runIdx = i
                    runStyle = st
                }
                runIsolated = isolate
                col += w
            }
            i += len
        }
        if (col > runCol) drawRun(canvas, text, runIdx, used, runCol, col - runCol, runStyle, y, runIsolated, reverseVideo)
    }

    fun drawCursor(canvas: Canvas, col: Int, y: Float, color: Int) {
        fillPaint.color = color
        val x = col * cellWidth
        canvas.drawRect(x, y, x + cellWidth, y + cellHeight, fillPaint)
    }

    private fun drawRun(
        canvas: Canvas,
        text: CharArray,
        start: Int,
        end: Int,
        col: Int,
        cols: Int,
        style: Long,
        y: Float,
        isolated: Boolean,
        reverseVideo: Boolean,
    ) {
        val effect = TextStyle.effect(style)
        var fg = TextStyle.foreColor(style)
        var bg = TextStyle.backColor(style)
        if (effect and TextStyle.BOLD != 0 && fg in 0..7) fg += 8
        var inverse = effect and TextStyle.INVERSE != 0
        if (reverseVideo) inverse = !inverse
        if (inverse) {
            val t = fg
            fg = bg
            bg = t
        }
        val x = col * cellWidth
        if (bg != TextStyle.COLOR_INDEX_BACKGROUND) {
            fillPaint.color = colors.resolve(bg)
            canvas.drawRect(x, y, x + cols * cellWidth, y + cellHeight, fillPaint)
        }
        if (effect and TextStyle.INVISIBLE != 0) return
        val decorated = effect and (TextStyle.UNDERLINE or TextStyle.STRIKETHROUGH) != 0
        if (!decorated && isBlank(text, start, end)) return
        var color = colors.resolve(fg)
        if (effect and TextStyle.DIM != 0) color = (color and 0x00ffffff) or (0x99 shl 24)
        textPaint.color = color
        textPaint.isFakeBoldText = effect and TextStyle.BOLD != 0
        textPaint.textSkewX = if (effect and TextStyle.ITALIC != 0) -0.25f else 0f
        textPaint.isUnderlineText = effect and TextStyle.UNDERLINE != 0
        textPaint.isStrikeThruText = effect and TextStyle.STRIKETHROUGH != 0
        val count = end - start
        if (isolated) {
            val cp = Character.codePointAt(text, start)
            val allowed = cols * cellWidth
            val measured = glyphWidths.getOrPut(cp) { textPaint.measureText(text, start, count) }
            if (measured > allowed + 0.5f) {
                canvas.save()
                canvas.scale(allowed / measured, 1f, x, y)
                canvas.drawText(text, start, count, x, y + baseline, textPaint)
                canvas.restore()
                return
            }
        }
        canvas.drawText(text, start, count, x, y + baseline, textPaint)
    }

    private fun isBlank(text: CharArray, start: Int, end: Int): Boolean {
        for (k in start until end) if (text[k] != ' ') return false
        return true
    }

    private fun needsIsolation(cp: Int): Boolean =
        cp >= 0x2190 && cp !in 0x2500..0x259F && cp !in 0x2800..0x28FF

    companion object {
        fun fitTextSize(typeface: Typeface, widthPx: Float, columns: Int): Float {
            val probe = Paint().apply {
                this.typeface = typeface
                textSize = 100f
            }
            val advance = probe.measureText("M")
            return 100f * (widthPx / columns) / advance
        }
    }
}

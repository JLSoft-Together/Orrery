package dev.ccm.orrery.remote.feature.terminal.domain

import kotlin.math.ceil

enum class ExtraKey(val id: String, val label: String?, val key: TermKey?, val shift: Boolean = false, val ctrl: Boolean = false) {
    Esc("esc", "Esc", TermKey.Escape),
    Tab("tab", "Tab", TermKey.Tab),
    Ctrl("ctrl", "Ctrl", null),
    Alt("alt", "Alt", null),
    ShiftTab("shift-tab", "Shift+Tab", TermKey.Tab, shift = true),
    CtrlC("ctrl-c", "^C", TermKey.KeyC, ctrl = true),
    Up("up", null, TermKey.Up),
    Down("down", null, TermKey.Down),
    Left("left", null, TermKey.Left),
    Right("right", null, TermKey.Right),
    Enter("enter", null, TermKey.Enter),
    ;

    companion object {
        val SCROLLING = listOf(Esc, Tab, Ctrl, Alt, ShiftTab, CtrlC)
        val FIXED = listOf(Up, Down, Left, Right, Enter)
    }
}

data class ExtraKeysLayout(val listWidth: Float, val more: Boolean) {
    companion object {
        const val GAP = 6f
        const val ARROW_GAP = 4f
        const val SIDE = 8f
        const val ARROW_WIDTH = 44f
        const val MORE_WIDTH = 22f
        const val HEIGHT = 52f

        fun widthOf(key: ExtraKey): Float {
            val label = key.label ?: return 44f
            val w = ceil(label.length * 8.4f + 14f)
            return if (w < 44f) 44f else w
        }

        val fixedWidth: Float
            get() = ExtraKey.FIXED.size * ARROW_WIDTH + (ExtraKey.FIXED.size - 1) * ARROW_GAP

        fun of(maxWidth: Float, keys: List<ExtraKey> = ExtraKey.SCROLLING): ExtraKeysLayout {
            val total = keys.sumOf { widthOf(it).toDouble() }.toFloat()
            val all = total + (keys.size - 1) * GAP
            val room = maxWidth - SIDE * 2 - fixedWidth
            if (all + SIDE <= room) return ExtraKeysLayout(all, false)
            val avail = room - MORE_WIDTH
            var count = 0
            var width = 0f
            for (k in keys) {
                val w = widthOf(k) + if (count > 0) GAP else 0f
                if (width + w > avail) break
                width += w
                count++
            }
            if (count == 0) width = widthOf(keys.first())
            return ExtraKeysLayout(width, true)
        }
    }
}

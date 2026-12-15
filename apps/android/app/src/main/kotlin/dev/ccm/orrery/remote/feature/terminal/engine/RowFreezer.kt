package dev.ccm.orrery.remote.feature.terminal.engine

import java.util.IdentityHashMap

internal class RowFreezer(private val historyLimit: Int = HISTORY_LIMIT) {
    private var screen = IdentityHashMap<TerminalRow, FrozenRow>()
    private val history = object : LinkedHashMap<TerminalRow, FrozenRow>(historyLimit, 0.75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<TerminalRow, FrozenRow>?): Boolean = size > historyLimit
    }

    fun screen(buffer: TerminalBuffer): List<FrozenRow> {
        val next = IdentityHashMap<TerminalRow, FrozenRow>(buffer.screenRows * 2)
        val out = ArrayList<FrozenRow>(buffer.screenRows)
        for (r in 0 until buffer.screenRows) {
            val row = buffer.row(r)
            val frozen = freeze(row)
            next[row] = frozen
            out += frozen
        }
        for ((row, frozen) in screen) if (!next.containsKey(row)) history[row] = frozen
        screen = next
        return out
    }

    fun history(buffer: TerminalBuffer, from: Int, toExclusive: Int): List<FrozenRow> {
        val start = maxOf(from, -buffer.activeTranscriptRows)
        val end = minOf(toExclusive, buffer.screenRows)
        if (start >= end) return emptyList()
        val out = ArrayList<FrozenRow>(end - start)
        for (r in start until end) {
            val row = buffer.row(r)
            val frozen = freeze(row)
            if (!screen.containsKey(row)) history[row] = frozen
            out += frozen
        }
        return out
    }

    fun clear() {
        screen = IdentityHashMap()
        history.clear()
    }

    private fun freeze(row: TerminalRow): FrozenRow {
        val known = screen[row] ?: history[row]
        if (known != null && known.version == row.version) return known
        return FrozenRow.of(row)
    }

    companion object {
        const val HISTORY_LIMIT = 512
    }
}

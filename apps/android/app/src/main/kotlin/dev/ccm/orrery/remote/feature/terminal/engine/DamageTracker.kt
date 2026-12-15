package dev.ccm.orrery.remote.feature.terminal.engine

class DamageTracker(rows: Int) {
    private var dirty = BooleanArray(rows)
    private var dirtyCount = 0
    var scrolledLines: Int = 0
        private set
    var full: Boolean = true
        private set

    val isEmpty: Boolean get() = dirtyCount == 0 && scrolledLines == 0 && !full

    fun markRow(row: Int) {
        if (row < 0 || row >= dirty.size || dirty[row]) return
        dirty[row] = true
        dirtyCount++
    }

    fun markRows(from: Int, toExclusive: Int) {
        for (r in from until toExclusive) markRow(r)
    }

    fun markScroll() {
        scrolledLines++
    }

    fun markFull() {
        full = true
    }

    fun resize(rows: Int) {
        dirty = BooleanArray(rows)
        dirtyCount = 0
        full = true
    }

    fun isDirty(row: Int): Boolean = full || (row in dirty.indices && dirty[row])

    fun dirtyRows(): IntArray {
        if (full) return IntArray(dirty.size) { it }
        val out = IntArray(dirtyCount)
        var n = 0
        for (r in dirty.indices) if (dirty[r]) out[n++] = r
        return out
    }

    fun snapshot(): Damage = Damage(if (full) dirty.size else dirtyCount, scrolledLines, full)

    fun consume(): Damage {
        val d = snapshot()
        dirty.fill(false)
        dirtyCount = 0
        scrolledLines = 0
        full = false
        return d
    }
}

data class Damage(val dirtyRows: Int, val scrolledLines: Int, val full: Boolean)

package dev.ccm.orrery.remote.feature.terminal.domain

class FrameStats(capacity: Int = 600) {
    private val samples = LongArray(capacity)
    private var count = 0
    private var next = 0
    var max: Long = 0
        private set
    var total: Long = 0
        private set
    var n: Long = 0
        private set

    fun add(value: Long) {
        samples[next] = value
        next = (next + 1) % samples.size
        if (count < samples.size) count++
        if (value > max) max = value
        total += value
        n++
    }

    fun clear() {
        count = 0
        next = 0
        max = 0
        total = 0
        n = 0
    }

    fun percentile(p: Double): Long {
        if (count == 0) return 0
        val sorted = samples.copyOf(count).also { it.sort() }
        val idx = ((p / 100.0) * (count - 1)).let { kotlin.math.round(it).toInt() }.coerceIn(0, count - 1)
        return sorted[idx]
    }

    fun mean(): Double = if (n == 0L) 0.0 else total.toDouble() / n

    companion object {
        fun percentileOf(values: LongArray, p: Double): Long {
            if (values.isEmpty()) return 0
            val sorted = values.copyOf().also { it.sort() }
            val idx = kotlin.math.round((p / 100.0) * (sorted.size - 1)).toInt().coerceIn(0, sorted.size - 1)
            return sorted[idx]
        }
    }
}

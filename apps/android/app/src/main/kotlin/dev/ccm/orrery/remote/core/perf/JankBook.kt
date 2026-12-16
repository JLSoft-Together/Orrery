package dev.ccm.orrery.remote.core.perf

import java.util.Locale

data class JankRow(
    val screen: String,
    val frames: Int,
    val janky: Int,
    val p50Ms: Int,
    val p90Ms: Int,
    val p99Ms: Int,
    val maxMs: Int,
) {
    val jankPercent: Double get() = if (frames == 0) 0.0 else janky * 100.0 / frames

    fun line(): String = String.format(
        Locale.ROOT,
        "screen=%s frames=%d janky=%d (%.1f%%) p50=%dms p90=%dms p99=%dms max=%dms",
        screen, frames, janky, jankPercent, p50Ms, p90Ms, p99Ms, maxMs,
    )
}

class JankBook {
    private class Bucket {
        var frames = 0
        var janky = 0
        var maxMs = 0
        val hist = IntArray(HIST_SIZE)
    }

    private val buckets = LinkedHashMap<String, Bucket>()

    @Synchronized
    fun record(screen: String, frameDurationNanos: Long, janky: Boolean) {
        val ms = (frameDurationNanos / 1_000_000L).coerceIn(0L, Int.MAX_VALUE.toLong()).toInt()
        val bucket = buckets.getOrPut(screen) { Bucket() }
        bucket.frames++
        if (janky) bucket.janky++
        if (ms > bucket.maxMs) bucket.maxMs = ms
        bucket.hist[ms.coerceAtMost(HIST_SIZE - 1)]++
    }

    @Synchronized
    fun drain(): List<JankRow> {
        val rows = buckets.map { (screen, b) ->
            JankRow(screen, b.frames, b.janky, percentile(b, 0.50), percentile(b, 0.90), percentile(b, 0.99), b.maxMs)
        }
        buckets.clear()
        return rows
    }

    private fun percentile(b: Bucket, q: Double): Int {
        if (b.frames == 0) return 0
        val target = kotlin.math.ceil(b.frames * q).toInt().coerceAtLeast(1)
        var seen = 0
        for (i in b.hist.indices) {
            seen += b.hist[i]
            if (seen >= target) return i
        }
        return b.maxMs
    }

    private companion object {
        const val HIST_SIZE = 512
    }
}

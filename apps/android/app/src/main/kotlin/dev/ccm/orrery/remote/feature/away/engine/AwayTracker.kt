package dev.ccm.orrery.remote.feature.away.engine

import dev.ccm.orrery.remote.feature.away.domain.AwayMark
import dev.ccm.orrery.remote.feature.away.domain.AwaySummary
import dev.ccm.orrery.remote.feature.away.domain.awayDue
import dev.ccm.orrery.remote.feature.away.domain.computeAway
import dev.ccm.orrery.remote.feature.away.domain.markFromSnapshot
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.json.JsonObject

interface AwayStore {
    suspend fun load(): Map<String, AwayMark>

    suspend fun save(marks: Map<String, AwayMark>)
}

class MemoryAwayStore(seed: Map<String, AwayMark> = emptyMap()) : AwayStore {
    var marks: Map<String, AwayMark> = seed

    override suspend fun load(): Map<String, AwayMark> = marks

    override suspend fun save(marks: Map<String, AwayMark>) {
        this.marks = marks.toMap()
    }
}

data class AwayFeed(val snapshot: JsonObject?, val fresh: Boolean)

class AwayTracker(
    private val store: AwayStore,
    private val source: () -> Map<String, AwayFeed>,
    private val now: () -> Long,
) {
    private val io = Mutex()
    private val summariesMap = LinkedHashMap<String, AwaySummary>()
    private val pending = LinkedHashMap<String, AwayMark>()
    private val shown = HashMap<String, AwayMark>()
    private var left = false

    val summaries: Map<String, AwaySummary> get() = synchronized(this) { summariesMap.toMap() }

    val pendingIds: Set<String> get() = synchronized(this) { pending.keys.toSet() }

    suspend fun leave() = io.withLock {
        val marks = synchronized(this) {
            if (left) return@withLock
            left = true
            for (id in summariesMap.keys) shown[id]?.let { pending[id] = it }
            summariesMap.clear()
            shown.clear()
            val at = now()
            val next = LinkedHashMap(pending)
            for ((id, feed) in source()) {
                val fresh = markFromSnapshot(feed.snapshot, at)
                val old = pending[id]
                next[id] = if (old == null) fresh else AwayMark(minOf(old.leftAt, at), old.ref, old.statuses)
            }
            next
        }
        store.save(marks)
    }

    suspend fun back(): Boolean = io.withLock {
        val at = now()
        val stored = store.load()
        var changed = false
        synchronized(this) {
            left = false
            for ((id, mark) in stored) if (awayDue(mark, at)) pending[id] = mark else changed = true
        }
        if (changed || stored.size != pendingIds.size) store.save(snapshotPending())
        evaluateLocked()
    }

    suspend fun evaluate(): Boolean = io.withLock { evaluateLocked() }

    private fun snapshotPending(): Map<String, AwayMark> = synchronized(this) { pending.toMap() }

    private suspend fun evaluateLocked(): Boolean {
        if (pendingIds.isEmpty()) return false
        val feeds = source()
        val at = now()
        var changed = false
        for (id in pendingIds.toList()) {
            val feed = feeds[id]
            if (feed == null || !feed.fresh || feed.snapshot == null) continue
            val mark = synchronized(this) { pending.remove(id) } ?: continue
            val summary = computeAway(feed.snapshot, mark, at)
            if (summary != null) {
                synchronized(this) {
                    summariesMap[id] = summary
                    shown[id] = mark
                }
            }
            changed = true
        }
        if (changed) store.save(snapshotPending())
        return changed
    }

    fun dismiss(machineId: String): Boolean = synchronized(this) {
        shown.remove(machineId)
        summariesMap.remove(machineId) != null
    }
}

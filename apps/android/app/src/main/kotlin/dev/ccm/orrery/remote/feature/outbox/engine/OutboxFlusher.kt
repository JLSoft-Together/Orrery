package dev.ccm.orrery.remote.feature.outbox.engine

import dev.ccm.orrery.remote.feature.outbox.data.OutboxFeed
import dev.ccm.orrery.remote.feature.outbox.data.OutboxSource
import dev.ccm.orrery.remote.feature.outbox.data.OutboxStore
import dev.ccm.orrery.remote.feature.outbox.domain.OUTBOX_KEEP_MILLIS
import dev.ccm.orrery.remote.feature.outbox.domain.OutboxEntry
import dev.ccm.orrery.remote.feature.outbox.domain.StoredState
import dev.ccm.orrery.remote.feature.outbox.domain.Verdict
import dev.ccm.orrery.remote.feature.outbox.domain.paneMarkerOf
import dev.ccm.orrery.remote.feature.outbox.domain.verdictOf
import dev.ccm.orrery.remote.remote.command.CommandResult
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

class OutboxFlusher(
    private val store: OutboxStore,
    private val source: OutboxSource,
    private val scope: CoroutineScope,
    private val now: () -> Long,
) {
    private val jobs = HashMap<String, Job>()
    private var root: Job? = null

    fun start() {
        if (root != null) return
        root = scope.launch {
            store.prune(now() - OUTBOX_KEEP_MILLIS)
            store.observeMachines().distinctUntilChanged().collect { machines -> sync(machines.toSet()) }
        }
    }

    fun stop() {
        root?.cancel()
        root = null
        jobs.values.forEach { it.cancel() }
        jobs.clear()
    }

    private fun sync(machines: Set<String>) {
        for ((id, job) in jobs.toList()) {
            if (id !in machines) {
                job.cancel()
                jobs.remove(id)
            }
        }
        for (id in machines) if (jobs[id]?.isActive != true) jobs[id] = scope.launch { watch(id) }
    }

    private suspend fun watch(machineId: String) {
        combine(store.observeMachine(machineId), source.feed(machineId)) { entries, feed -> entries to feed }
            .collectLatest { (entries, feed) -> if (feed.ready) flush(machineId, entries, feed) }
    }

    suspend fun flush(machineId: String, entries: List<OutboxEntry>, feed: OutboxFeed) {
        val blockedPanes = HashSet<String>()
        for (entry in entries) {
            if (entry.paneKey in blockedPanes) continue
            val verdict = verdictOf(entry, now(), feed.role, paneMarkerOf(feed.workspace, entry.paneKey))
            when (verdict) {
                Verdict.Send -> if (!deliver(machineId, entry)) return
                Verdict.TurnChanged -> {
                    if (entry.state != StoredState.Held) withContext(NonCancellable) { store.setState(entry.id, StoredState.Held) }
                    blockedPanes += entry.paneKey
                }
                Verdict.Skip -> Unit
                Verdict.Expired, Verdict.NeedsRole, Verdict.PaneUnknown -> blockedPanes += entry.paneKey
            }
        }
    }

    private suspend fun deliver(machineId: String, entry: OutboxEntry): Boolean = withContext(NonCancellable) {
        val fields = buildJsonObject {
            put("paneKey", JsonPrimitive(entry.paneKey))
            put("text", JsonPrimitive(entry.text))
        }
        when (val result = source.commands(machineId).run("ws.send", fields)) {
            is CommandResult.Ok -> {
                store.remove(entry.id)
                true
            }
            is CommandResult.Failed -> {
                if (result.error.code == "offline") {
                    false
                } else {
                    store.setState(entry.id, StoredState.Failed)
                    true
                }
            }
        }
    }
}

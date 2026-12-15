package dev.ccm.orrery.remote.feature.away.engine

import dev.ccm.orrery.remote.feature.away.domain.AwayGroup
import dev.ccm.orrery.remote.feature.away.domain.AwaySummary
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.update

class AwayController(
    private val tracker: AwayTracker,
    private val peek: suspend (String, suspend () -> Unit) -> Unit,
) {
    private val summariesFlow = MutableStateFlow<Map<String, AwaySummary>>(emptyMap())
    private val filters = MutableStateFlow<Map<String, AwayGroup>>(emptyMap())

    val summaries: StateFlow<Map<String, AwaySummary>> = summariesFlow.asStateFlow()

    val pendingIds: Set<String> get() = tracker.pendingIds

    private fun sync() {
        summariesFlow.value = tracker.summaries
    }

    suspend fun back() {
        tracker.back()
        sync()
        for (id in tracker.pendingIds) peek(id) { evaluate() }
    }

    suspend fun leave() {
        filters.value = emptyMap()
        tracker.leave()
        sync()
    }

    suspend fun evaluate() {
        if (tracker.evaluate()) sync()
    }

    fun dismiss(machineId: String) {
        if (tracker.dismiss(machineId)) sync()
        filters.update { it - machineId }
    }

    fun toggle(machineId: String, group: AwayGroup) {
        filters.update { if (it[machineId] == group) it - machineId else it + (machineId to group) }
    }

    fun selected(machineId: String): Flow<AwayGroup?> = filters.map { it[machineId] }.distinctUntilChanged()

    fun summary(machineId: String): Flow<AwaySummary?> = summariesFlow.map { it[machineId] }.distinctUntilChanged()

    fun ids(machineId: String): Flow<Set<String>?> = combine(summariesFlow, filters) { summaries, groups ->
        val summary = summaries[machineId]
        val group = groups[machineId]
        if (summary == null || group == null) null else summary.idsOf(group).toSet()
    }.distinctUntilChanged()
}

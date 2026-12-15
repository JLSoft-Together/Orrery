package dev.ccm.orrery.remote.feature.outbox.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.outbox.data.OutboxSource
import dev.ccm.orrery.remote.feature.outbox.data.OutboxStore
import dev.ccm.orrery.remote.feature.outbox.domain.PendingItem
import dev.ccm.orrery.remote.feature.outbox.domain.PendingKind
import dev.ccm.orrery.remote.feature.outbox.domain.StoredState
import dev.ccm.orrery.remote.feature.outbox.domain.toPending
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

const val OUTBOX_TICK_MILLIS = 30_000L

class OutboxViewModel(
    val machineId: String,
    val paneKey: String,
    private val store: OutboxStore,
    source: OutboxSource,
    private val now: () -> Long,
    tickMillis: Long = OUTBOX_TICK_MILLIS,
) : ViewModel() {
    private val ticks = flow {
        while (true) {
            emit(Unit)
            delay(tickMillis)
        }
    }

    val items: StateFlow<List<PendingItem>> = combine(
        store.observePane(machineId, paneKey),
        source.feed(machineId).map { it.role },
        ticks,
    ) { entries, role, _ -> toPending(entries, now(), role) }
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STOP_TIMEOUT_MILLIS), emptyList())

    fun discard(id: Long) {
        viewModelScope.launch { store.remove(id) }
    }

    fun take(id: Long, onText: (String) -> Unit) {
        viewModelScope.launch {
            val entry = store.find(id) ?: return@launch
            store.remove(id)
            onText(entry.text)
        }
    }

    fun sendAnyway(item: PendingItem) {
        if (item.kind != PendingKind.Held && item.kind != PendingKind.Failed) return
        viewModelScope.launch { store.setState(item.id, StoredState.Forced) }
    }

    private companion object {
        const val STOP_TIMEOUT_MILLIS = 5_000L
    }
}

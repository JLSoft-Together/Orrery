package dev.ccm.orrery.remote.feature.outbox.di

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.feature.outbox.api.Enqueued
import dev.ccm.orrery.remote.feature.outbox.api.OutboxEntryPoint
import dev.ccm.orrery.remote.feature.outbox.data.OutboxSource
import dev.ccm.orrery.remote.feature.outbox.data.OutboxStore
import dev.ccm.orrery.remote.feature.outbox.domain.OUTBOX_MAX_PER_PANE
import dev.ccm.orrery.remote.feature.outbox.domain.paneMarkerOf
import dev.ccm.orrery.remote.feature.outbox.domain.sendableText
import dev.ccm.orrery.remote.feature.outbox.engine.OutboxFlusher
import dev.ccm.orrery.remote.feature.outbox.ui.OutboxViewModel
import dev.ccm.orrery.remote.feature.outbox.ui.PendingActions
import dev.ccm.orrery.remote.feature.outbox.ui.PendingList
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.first

class OutboxModule(
    private val store: OutboxStore,
    private val source: OutboxSource,
    scope: CoroutineScope,
    private val now: () -> Long,
) : OutboxEntryPoint {
    private val flusher = OutboxFlusher(store, source, scope, now)

    fun start() = flusher.start()

    override suspend fun enqueue(machineId: String, paneKey: String, text: String): Enqueued {
        val clean = sendableText(text) ?: return Enqueued.Rejected
        if (store.count(machineId, paneKey) >= OUTBOX_MAX_PER_PANE) return Enqueued.Full
        val marker = paneMarkerOf(source.feed(machineId).first().workspace, paneKey) ?: 0L
        store.add(machineId, paneKey, marker, clean, now())
        return Enqueued.Queued
    }

    @Composable
    override fun Pending(machineId: String, paneKey: String, onEdit: (String) -> Unit, modifier: Modifier) {
        val vm: OutboxViewModel = viewModel(
            key = "outbox-$machineId-$paneKey",
            factory = viewModelFactory { initializer { OutboxViewModel(machineId, paneKey, store, source, now) } },
        )
        val items by vm.items.collectAsStateWithLifecycle()
        PendingList(
            items = items,
            actions = PendingActions(
                onEdit = { vm.take(it.id, onEdit) },
                onDiscard = { vm.discard(it.id) },
                onSendAnyway = vm::sendAnyway,
            ),
            modifier = modifier,
        )
    }
}

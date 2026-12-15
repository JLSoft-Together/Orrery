package dev.ccm.orrery.remote.feature.away.di

import androidx.compose.animation.animateContentSize
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.feature.away.api.AwayEntry
import dev.ccm.orrery.remote.feature.away.engine.AwayController
import dev.ccm.orrery.remote.feature.away.engine.AwayFeed
import dev.ccm.orrery.remote.feature.away.engine.AwayStore
import dev.ccm.orrery.remote.feature.away.engine.AwayTracker
import dev.ccm.orrery.remote.feature.away.ui.AwayCard
import dev.ccm.orrery.remote.remote.host.RemoteHost
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.merge
import kotlinx.coroutines.launch

@OptIn(ExperimentalCoroutinesApi::class)
class AwayModule(
    private val host: RemoteHost,
    store: AwayStore,
    private val scope: CoroutineScope,
    now: () -> Long,
) : AwayEntry {
    private val tracker = AwayTracker(store, ::feeds, now)
    val controller = AwayController(tracker) { id, onFresh -> host.peek(id, onFresh = onFresh) }

    private fun feeds(): Map<String, AwayFeed> = host.all.value.mapValues { (_, bundle) ->
        val view = bundle.store.view.value
        AwayFeed(view.snapshot, fresh = !view.stale && !view.fromCache)
    }

    fun start() {
        scope.launch {
            host.all.flatMapLatest { bundles ->
                val flows: List<Flow<*>> = bundles.values.map { it.store.view }
                if (flows.isEmpty()) emptyFlow() else merge(*flows.toTypedArray())
            }.collect { if (controller.pendingIds.isNotEmpty()) controller.evaluate() }
        }
    }

    override fun ids(machineId: String): Flow<Set<String>?> = controller.ids(machineId)

    override fun onForeground(foreground: Boolean) {
        scope.launch { if (foreground) controller.back() else controller.leave() }
    }

    @Composable
    override fun Slot(machineId: String) {
        val summary by remember(machineId) { controller.summary(machineId) }.collectAsStateWithLifecycle(null)
        val selected by remember(machineId) { controller.selected(machineId) }.collectAsStateWithLifecycle(null)
        Box(Modifier.animateContentSize()) {
            summary?.let {
                AwayCard(it, selected, onSelect = { g -> controller.toggle(machineId, g) }, onSeen = { controller.dismiss(machineId) })
            }
        }
    }
}

package dev.ccm.orrery.remote.feature.monitor.di

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.feature.monitor.api.MonitorEntry
import dev.ccm.orrery.remote.feature.monitor.api.MonitorRoute
import dev.ccm.orrery.remote.feature.monitor.data.RemoteMonitorSource
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSource
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorTabContent
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorViewModel
import dev.ccm.orrery.remote.feature.monitor.ui.SessionDetailContent
import dev.ccm.orrery.remote.feature.monitor.ui.SessionDetailViewModel
import dev.ccm.orrery.remote.feature.monitor.ui.SubagentTimelineStrip
import dev.ccm.orrery.remote.remote.host.RemoteHost
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map

class MonitorModule(
    private val host: RemoteHost,
    private val viewPrefs: ViewPrefsRepository,
    private val dispatcher: CoroutineDispatcher = Dispatchers.Default,
) : MonitorEntry {
    private fun source(machineId: String): MonitorSource {
        val bundle = host.bundle(machineId)
        val name = host.machines.all.firstOrNull { it.id == machineId }?.displayName.orEmpty()
        return RemoteMonitorSource(name, bundle.store, bundle.connection)
    }

    @Composable
    override fun Tab(machineId: String, onOpenPane: (String) -> Unit, modifier: Modifier, topBar: Boolean) {
        var detail by rememberSaveable(machineId) { mutableStateOf<String?>(null) }
        val open = detail
        if (open == null) {
            val vm: MonitorViewModel = viewModel(
                key = "monitor-tab-$machineId",
                factory = viewModelFactory { initializer { MonitorViewModel(source(machineId), viewPrefs, dispatcher) } },
            )
            MonitorTabContent(vm, onOpenDetail = { detail = it }, modifier = modifier, topBar = topBar)
        } else {
            BackHandler { detail = null }
            Detail(machineId, open, onBack = { detail = null }, onOpenPane = onOpenPane, modifier = modifier)
        }
    }

    @Composable
    override fun Detail(machineId: String, terminalId: String, onBack: () -> Unit, onOpenPane: (String) -> Unit, modifier: Modifier) {
        val vm: SessionDetailViewModel = viewModel(
            key = "monitor-detail-$machineId-$terminalId",
            factory = viewModelFactory { initializer { SessionDetailViewModel(source(machineId), terminalId, dispatcher) } },
        )
        SessionDetailContent(vm, onBack = onBack, onOpenTerminal = onOpenPane, modifier = modifier)
    }

    @Composable
    override fun TimelineStrip(machineId: String, terminalId: String?, modifier: Modifier) {
        val snapshots = remember(machineId) {
            source(machineId).input.map { it.snapshot }.distinctUntilChanged { a, b -> a === b }
        }
        val snapshot by snapshots.collectAsStateWithLifecycle(initialValue = null)
        SubagentTimelineStrip(snapshot, terminalId, nowMillis = System.currentTimeMillis(), modifier = modifier)
    }
}

fun EntryProviderScope<NavKey>.monitorEntries(entry: MonitorEntry, onBack: () -> Unit, onOpenPane: (String) -> Unit) {
    entry<MonitorRoute> { route ->
        entry.Detail(route.machineId, route.terminalId, onBack = onBack, onOpenPane = onOpenPane)
    }
}

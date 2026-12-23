package dev.ccm.orrery.remote.feature.home.di

import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.BuildConfig
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.home.api.HomeRoute
import dev.ccm.orrery.remote.feature.pairing.api.PairingRoute
import dev.ccm.orrery.remote.feature.home.ui.HomeActions
import dev.ccm.orrery.remote.feature.home.ui.HomeScreen
import dev.ccm.orrery.remote.feature.home.ui.HomeViewModel
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSpikeRoute
import dev.ccm.orrery.remote.feature.chat.api.machineHomeRoute

fun EntryProviderScope<NavKey>.homeEntries(
    graph: AppGraph,
    navigator: Navigator,
    onPair: () -> Unit,
    onStates: () -> Unit = {},
    onOpenInbox: () -> Unit = {},
    banner: @androidx.compose.runtime.Composable () -> Unit = {},
) {
    entry<HomeRoute> {
        val vm: HomeViewModel = viewModel(
            factory = viewModelFactory { initializer { HomeViewModel(graph.home.source, graph.clock) } },
        )
        val state by vm.state.collectAsStateWithLifecycle()
        val actions = remember(vm, navigator) {
            HomeActions(
                onOpen = { id -> vm.open(id) { navigator.go(machineHomeRoute(id, graph.host.find(id)?.store?.view?.value?.chatEnabled == true)) } },
                onPair = onPair,
                onPaste = { navigator.go(PairingRoute(paste = true)) },
                onStates = onStates,
                onOpenInbox = onOpenInbox,
                onRetryNow = vm::retryNow,
                onReconnect = vm::reconnect,
                onRename = vm::rename,
                onForget = vm::forget,
                onCleanDuplicates = { ids -> vm.forgetAll(ids) {} },
                onTerminalSpike = if (BuildConfig.DEBUG) ({ navigator.go(TerminalSpikeRoute) }) else null,
            )
        }
        HomeScreen(state = state, actions = actions, nowMillis = graph.clock::nowMillis, banner = banner)
    }
}

package dev.ccm.orrery.remote.core.nav

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import dev.ccm.orrery.remote.feature.pairing.api.PairingRoute
import dev.ccm.orrery.remote.feature.pairing.di.pairingEntries
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.navigation3.rememberViewModelStoreNavEntryDecorator
import androidx.navigation3.runtime.entryProvider
import androidx.navigation3.runtime.rememberNavBackStack
import androidx.navigation3.runtime.rememberSaveableStateHolderNavEntryDecorator
import androidx.navigation3.ui.NavDisplay
import dev.ccm.orrery.remote.core.bootstrap.BootFailedScreen
import dev.ccm.orrery.remote.core.bootstrap.BootSplash
import dev.ccm.orrery.remote.core.bootstrap.BootState
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.feature.home.api.HomeRoute
import dev.ccm.orrery.remote.feature.home.di.homeEntries
import dev.ccm.orrery.remote.feature.migration.api.PairAgainRoute
import dev.ccm.orrery.remote.feature.migration.di.migrationEntries
import dev.ccm.orrery.remote.feature.terminal.di.terminalEntries

@Composable
fun AppNav(graph: AppGraph) {
    val boot by graph.boot.flow.collectAsStateWithLifecycle()
    when (boot) {
        BootState.Starting -> BootSplash()
        is BootState.Failed -> BootFailedScreen(busy = false, onRetry = { graph.boot.retry() })
        BootState.Ready -> ReadyNav(graph)
    }
}

@Composable
private fun ReadyNav(graph: AppGraph) {
    val start = if (graph.migration.needsRepair) PairAgainRoute else HomeRoute
    val backStack = rememberNavBackStack(start)
    val navigator = remember(backStack) { Navigator(backStack) }
    val pendingPair by graph.pairing.links.pending.collectAsStateWithLifecycle()
    LaunchedEffect(pendingPair) {
        val route = pendingPair ?: return@LaunchedEffect
        graph.pairing.links.consume(route)
        navigator.go(route)
    }
    NavDisplay(
        backStack = backStack,
        onBack = { navigator.back() },
        entryDecorators = listOf(
            rememberSaveableStateHolderNavEntryDecorator(),
            rememberViewModelStoreNavEntryDecorator(),
        ),
        entryProvider = entryProvider {
            homeEntries(graph, navigator)
            migrationEntries(
                graph,
                onPairAgain = { navigator.replace(PairingRoute()) },
                onLater = { navigator.replace(HomeRoute) },
            )
            pairingEntries(graph.pairing, onClose = { navigator.back() }, onPaired = { navigator.back() })
            terminalEntries()
        },
    )
}

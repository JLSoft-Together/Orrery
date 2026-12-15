package dev.ccm.orrery.remote.core.nav

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.lifecycle.viewmodel.navigation3.rememberViewModelStoreNavEntryDecorator
import androidx.navigation3.runtime.entryProvider
import androidx.navigation3.runtime.rememberNavBackStack
import androidx.navigation3.runtime.rememberSaveableStateHolderNavEntryDecorator
import androidx.navigation3.ui.NavDisplay
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.feature.home.api.HomeRoute
import dev.ccm.orrery.remote.feature.home.di.homeEntries
import dev.ccm.orrery.remote.feature.migration.di.migrationEntries
import dev.ccm.orrery.remote.feature.terminal.di.terminalEntries

@Composable
fun AppNav(graph: AppGraph) {
    val backStack = rememberNavBackStack(HomeRoute)
    val navigator = remember(backStack) { Navigator(backStack) }
    NavDisplay(
        backStack = backStack,
        onBack = { navigator.back() },
        entryDecorators = listOf(
            rememberSaveableStateHolderNavEntryDecorator(),
            rememberViewModelStoreNavEntryDecorator(),
        ),
        entryProvider = entryProvider {
            homeEntries(graph, navigator)
            migrationEntries(graph)
            terminalEntries()
        },
    )
}

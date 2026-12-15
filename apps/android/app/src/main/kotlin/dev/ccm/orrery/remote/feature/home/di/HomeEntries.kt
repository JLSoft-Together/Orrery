package dev.ccm.orrery.remote.feature.home.di

import androidx.compose.runtime.remember
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.home.api.HomeRoute
import dev.ccm.orrery.remote.feature.home.ui.HomeScreen
import dev.ccm.orrery.remote.feature.migration.api.MigrationSpikeRoute
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSpikeRoute

fun EntryProviderScope<NavKey>.homeEntries(graph: AppGraph, navigator: Navigator) {
    entry<HomeRoute> {
        val proto = remember { runCatching { graph.ffi.protoVersion() }.getOrNull() }
        HomeScreen(
            protoVersion = proto,
            onTerminalSpike = { navigator.go(TerminalSpikeRoute) },
            onMigrationSpike = { navigator.go(MigrationSpikeRoute) },
        )
    }
}

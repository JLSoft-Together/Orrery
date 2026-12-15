package dev.ccm.orrery.remote.feature.migration.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.feature.migration.api.MigrationSpikeRoute
import dev.ccm.orrery.remote.feature.migration.ui.MigrationSpikeScreen
import dev.ccm.orrery.remote.feature.migration.ui.MigrationSpikeViewModel

fun EntryProviderScope<NavKey>.migrationEntries(graph: AppGraph) {
    entry<MigrationSpikeRoute> {
        val vm: MigrationSpikeViewModel = viewModel(factory = viewModelFactory { initializer { MigrationSpikeViewModel(graph.migration) } })
        MigrationSpikeScreen(vm)
    }
}

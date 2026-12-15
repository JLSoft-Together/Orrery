package dev.ccm.orrery.remote.feature.migration.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.feature.migration.api.PairAgainRoute
import dev.ccm.orrery.remote.feature.migration.domain.failureReason
import dev.ccm.orrery.remote.feature.migration.ui.PairAgainScreen
import dev.ccm.orrery.remote.feature.migration.ui.PairAgainViewModel

fun EntryProviderScope<NavKey>.migrationEntries(graph: AppGraph, onPairAgain: () -> Unit, onLater: () -> Unit) {
    entry<PairAgainRoute> {
        val vm: PairAgainViewModel = viewModel(
            factory = viewModelFactory {
                initializer {
                    PairAgainViewModel(
                        reason = graph.migration.outcome.value?.failureReason(),
                        loadMachines = { graph.machines.load().filter { !it.revoked }.map { it.displayName } },
                        acknowledge = { graph.migration.ackRepair() },
                    )
                }
            },
        )
        PairAgainScreen(vm, onPairAgain = onPairAgain, onLater = onLater)
    }
}

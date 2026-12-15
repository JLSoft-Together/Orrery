package dev.ccm.orrery.remote.feature.machinestate.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.machinestate.api.MachineStateRoute
import dev.ccm.orrery.remote.feature.machinestate.ui.MachineStateScreen
import dev.ccm.orrery.remote.feature.machinestate.ui.MachineStateViewModel
import dev.ccm.orrery.remote.feature.pipeline.api.PipelineRoute

fun EntryProviderScope<NavKey>.machineStateEntries(graph: AppGraph, navigator: Navigator) {
    entry<MachineStateRoute> {
        val vm: MachineStateViewModel = viewModel(
            factory = viewModelFactory { initializer { MachineStateViewModel(graph.machineState.source) } },
        )
        MachineStateScreen(
            vm = vm,
            onBack = navigator::back,
            onPipeline = { machineId -> navigator.go(PipelineRoute(machineId)) },
            nowClock = graph.clock::nowMillis,
        )
    }
}

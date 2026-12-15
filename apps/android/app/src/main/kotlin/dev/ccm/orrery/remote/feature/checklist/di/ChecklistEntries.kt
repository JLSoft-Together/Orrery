package dev.ccm.orrery.remote.feature.checklist.di

import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.i18n.resolve
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.checklist.api.ChecklistRoute
import dev.ccm.orrery.remote.feature.checklist.ui.ChecklistScreen
import dev.ccm.orrery.remote.feature.checklist.ui.ChecklistViewModel

fun EntryProviderScope<NavKey>.checklistEntries(graph: AppGraph, navigator: Navigator) {
    entry<ChecklistRoute> { route ->
        val resources = LocalContext.current.resources
        val vm: ChecklistViewModel = viewModel(
            key = "checklist-${route.machineId}-${route.root}",
            factory = viewModelFactory {
                initializer { ChecklistViewModel(route.machineId, route.root, graph.checklist.source) { it.resolve(resources) } }
            },
        )
        ChecklistScreen(vm, onBack = navigator::back)
    }
}

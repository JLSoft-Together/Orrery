package dev.ccm.orrery.remote.feature.pipeline.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.pipeline.api.PipelineRoute
import dev.ccm.orrery.remote.feature.pipeline.ui.PipelineScreen
import dev.ccm.orrery.remote.feature.pipeline.ui.PipelineViewModel
import dev.ccm.orrery.remote.feature.terminal.api.TerminalRoute

fun EntryProviderScope<NavKey>.pipelineEntries(graph: AppGraph, navigator: Navigator) {
    entry<PipelineRoute> { route ->
        val vm: PipelineViewModel = viewModel(
            key = "pipeline-${route.machineId}",
            factory = viewModelFactory { initializer { PipelineViewModel(route.machineId, graph.pipeline.source) } },
        )
        PipelineScreen(
            vm = vm,
            onBack = navigator::back,
            onOpenPane = { pane, chatEnabled ->
                navigator.go(
                    if (pane.isAgent && chatEnabled) {
                        ChatRoute(route.machineId, pane.key)
                    } else {
                        TerminalRoute(route.machineId, pane.key, pane.sessionId)
                    },
                )
            },
        )
    }
}

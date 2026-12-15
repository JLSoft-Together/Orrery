package dev.ccm.orrery.remote.feature.viewers.di

import androidx.compose.ui.platform.LocalContext
import androidx.compose.runtime.Composable
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.viewers.api.RunLogRoute
import dev.ccm.orrery.remote.feature.viewers.api.RunRoute
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunLogScreen
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunLogViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunScreen
import dev.ccm.orrery.remote.feature.viewers.ui.run.RunViewModel
import dev.ccm.orrery.remote.feature.viewers.domain.baseName

@Composable
private fun runLogViewModel(graph: AppGraph, route: RunLogRoute): RunLogViewModel {
    val resources = LocalContext.current.resources
    return viewModel(
        key = "runlog-${route.machineId}-${route.sessionId}",
        factory = viewModelFactory {
            initializer {
                RunLogViewModel(route.machineId, route.sessionId, route.cwd, graph.viewers.source, graph.viewers.drafts) { resources.getString(R.string.run_log_crash_prompt) }
            }
        },
    )
}

fun EntryProviderScope<NavKey>.runEntries(graph: AppGraph, navigator: Navigator) {
    entry<RunRoute> { route ->
        val vm: RunViewModel = viewModel(
            key = "run-${route.machineId}-${route.root}",
            factory = viewModelFactory { initializer { RunViewModel(route.machineId, route.root, graph.viewers.source) } },
        )
        RunScreen(
            vm = vm,
            onBack = navigator::back,
            onOpenLog = { session ->
                val cwd = session.cwd.ifEmpty { route.root }
                val title = session.configName.ifEmpty { baseName(route.root) }
                navigator.go(RunLogRoute(route.machineId, session.id, title, cwd))
            },
        )
    }
    entry<RunLogRoute> { route ->
        RunLogScreen(
            vm = runLogViewModel(graph, route),
            title = route.title,
            onBack = navigator::back,
            onOpenChat = { paneKey -> navigator.go(ChatRoute(route.machineId, paneKey)) },
        )
    }
}

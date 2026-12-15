package dev.ccm.orrery.remote.feature.viewers.di

import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.i18n.resolve
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.viewers.api.ChangesRoute
import dev.ccm.orrery.remote.feature.viewers.api.DiffPagerRoute
import dev.ccm.orrery.remote.feature.viewers.api.DiffRoute
import dev.ccm.orrery.remote.feature.viewers.api.LogRoute
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesScreen
import dev.ccm.orrery.remote.feature.viewers.ui.changes.ChangesViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.DiffPagerScreen
import dev.ccm.orrery.remote.feature.viewers.ui.diff.DiffPanelViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.DiffScreen
import dev.ccm.orrery.remote.feature.viewers.ui.diff.ReviewViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.diffRequestOf

@Composable
private fun reviewViewModel(graph: AppGraph, machineId: String, root: String): ReviewViewModel {
    val resources = LocalContext.current.resources
    return viewModel(
        key = "review-$machineId-$root",
        factory = viewModelFactory {
            initializer {
                ReviewViewModel(machineId, root, graph.viewers.source, graph.viewers.reviews.of(machineId, root), graph.viewers.drafts) { it.resolve(resources) }
            }
        },
    )
}

@Composable
private fun panelViewModel(graph: AppGraph, machineId: String, root: String, path: String, type: String, extra: Map<String, String>): DiffPanelViewModel =
    viewModel(
        key = "diff-$machineId-$root-$type-$path",
        factory = viewModelFactory {
            initializer { DiffPanelViewModel(machineId, diffRequestOf(root, path, type, extra), graph.viewers.source) }
        },
    )

fun EntryProviderScope<NavKey>.diffEntries(graph: AppGraph, navigator: Navigator) {
    entry<ChangesRoute> { route ->
        val vm: ChangesViewModel = viewModel(
            key = "changes-${route.machineId}-${route.root}",
            factory = viewModelFactory { initializer { ChangesViewModel(route.machineId, route.root, graph.viewers.source) } },
        )
        ChangesScreen(
            vm = vm,
            review = reviewViewModel(graph, route.machineId, route.root),
            onBack = navigator::back,
            onOpenDiff = { paths, index -> navigator.go(DiffPagerRoute(route.machineId, route.root, paths, index)) },
            onOpenLog = { navigator.go(LogRoute(route.machineId, route.root)) },
            onOpenChat = { paneKey -> navigator.go(ChatRoute(route.machineId, paneKey)) },
        )
    }
    entry<DiffRoute> { route ->
        DiffScreen(
            vm = panelViewModel(graph, route.machineId, route.root, route.path, route.type, route.extra),
            review = reviewViewModel(graph, route.machineId, route.root),
            onBack = navigator::back,
            onOpenChat = { paneKey -> navigator.go(ChatRoute(route.machineId, paneKey)) },
        )
    }
    entry<DiffPagerRoute> { route ->
        DiffPagerScreen(
            paths = route.paths,
            initial = route.initial,
            review = reviewViewModel(graph, route.machineId, route.root),
            panelFor = { path -> panelViewModel(graph, route.machineId, route.root, path, "git.diff", emptyMap()) },
            onBack = navigator::back,
            onOpenChat = { paneKey -> navigator.go(ChatRoute(route.machineId, paneKey)) },
        )
    }
}

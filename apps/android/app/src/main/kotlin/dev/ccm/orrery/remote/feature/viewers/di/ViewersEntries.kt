package dev.ccm.orrery.remote.feature.viewers.di

import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.checklist.api.ChecklistRoute
import dev.ccm.orrery.remote.feature.viewers.api.ChangesRoute
import dev.ccm.orrery.remote.feature.viewers.api.ExplorerRoute
import dev.ccm.orrery.remote.feature.viewers.api.FileRoute
import dev.ccm.orrery.remote.feature.viewers.api.LogRoute
import dev.ccm.orrery.remote.feature.testdev.api.TestDevRoute
import dev.ccm.orrery.remote.feature.viewers.api.RunRoute
import dev.ccm.orrery.remote.feature.viewers.api.ViewerMenuRoute
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerTool
import dev.ccm.orrery.remote.feature.viewers.domain.viewerTools
import dev.ccm.orrery.remote.feature.viewers.ui.ExplorerScreen
import dev.ccm.orrery.remote.feature.viewers.ui.ExplorerViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.FileScreen
import dev.ccm.orrery.remote.feature.viewers.ui.FileViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.ViewerMenuScreen
import dev.ccm.orrery.remote.remote.store.MachineView

typealias ToolRoutes = Map<ViewerTool, (machineId: String, root: String) -> NavKey>

val DefaultToolRoutes: ToolRoutes = mapOf(
    ViewerTool.Explorer to { machineId, root -> ExplorerRoute(machineId, root) },
    ViewerTool.Changes to { machineId, root -> ChangesRoute(machineId, root) },
    ViewerTool.Log to { machineId, root -> LogRoute(machineId, root) },
    ViewerTool.Checklist to { machineId, root -> ChecklistRoute(machineId, root) },
    ViewerTool.Run to { machineId, root -> RunRoute(machineId, root) },
    ViewerTool.TestDev to { machineId, _ -> TestDevRoute(machineId) },
)

fun EntryProviderScope<NavKey>.viewersEntries(graph: AppGraph, navigator: Navigator, tools: ToolRoutes = DefaultToolRoutes) {
    diffEntries(graph, navigator)
    gitEntries(graph, navigator)
    runEntries(graph, navigator)
    entry<ViewerMenuRoute> { route ->
        val view by remember(route.machineId) { graph.viewers.source.view(route.machineId) }.collectAsStateWithLifecycle(MachineView())
        ViewerMenuScreen(
            root = route.root,
            tools = viewerTools(view::hasCap, tools.keys),
            onPick = { tool -> tools[tool]?.let { navigator.replace(it(route.machineId, route.root)) } },
            onBack = navigator::back,
        )
    }
    entry<ExplorerRoute> { route ->
        val vm: ExplorerViewModel = viewModel(
            key = "explorer-${route.machineId}-${route.root}",
            factory = viewModelFactory { initializer { ExplorerViewModel(route.machineId, route.root, graph.viewers.source) } },
        )
        ExplorerScreen(
            vm = vm,
            onBack = navigator::back,
            onOpenFile = { path -> navigator.go(FileRoute(route.machineId, route.root, path)) },
        )
    }
    entry<FileRoute> { route ->
        val vm: FileViewModel = viewModel(
            key = "file-${route.machineId}-${route.path}",
            factory = viewModelFactory { initializer { FileViewModel(route.machineId, route.root, route.path, route.line, graph.viewers.source) } },
        )
        FileScreen(vm = vm, onBack = navigator::back)
    }
}

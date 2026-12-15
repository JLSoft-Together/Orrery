package dev.ccm.orrery.remote.feature.viewers.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.viewers.api.BranchesRoute
import dev.ccm.orrery.remote.feature.viewers.api.CommitRoute
import dev.ccm.orrery.remote.feature.viewers.api.DiffRoute
import dev.ccm.orrery.remote.feature.viewers.api.LogRoute
import dev.ccm.orrery.remote.feature.viewers.ui.git.BranchesScreen
import dev.ccm.orrery.remote.feature.viewers.ui.git.BranchesViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.git.CommitScreen
import dev.ccm.orrery.remote.feature.viewers.ui.git.CommitViewModel
import dev.ccm.orrery.remote.feature.viewers.ui.git.LogScreen
import dev.ccm.orrery.remote.feature.viewers.ui.git.LogViewModel

fun EntryProviderScope<NavKey>.gitEntries(graph: AppGraph, navigator: Navigator) {
    entry<LogRoute> { route ->
        val vm: LogViewModel = viewModel(
            key = "log-${route.machineId}-${route.root}",
            factory = viewModelFactory { initializer { LogViewModel(route.machineId, route.root, graph.viewers.source) } },
        )
        LogScreen(
            vm = vm,
            onBack = navigator::back,
            onOpenCommit = { commit -> navigator.go(CommitRoute(route.machineId, route.root, commit.hash)) },
            onOpenBranches = { navigator.go(BranchesRoute(route.machineId, route.root)) },
        )
    }
    entry<BranchesRoute> { route ->
        val vm: BranchesViewModel = viewModel(
            key = "branches-${route.machineId}-${route.root}",
            factory = viewModelFactory { initializer { BranchesViewModel(route.machineId, route.root, graph.viewers.source) } },
        )
        BranchesScreen(vm = vm, onBack = navigator::back)
    }
    entry<CommitRoute> { route ->
        val vm: CommitViewModel = viewModel(
            key = "commit-${route.machineId}-${route.hash}",
            factory = viewModelFactory { initializer { CommitViewModel(route.machineId, route.root, route.hash, graph.viewers.source) } },
        )
        CommitScreen(
            vm = vm,
            onBack = navigator::back,
            onOpenFile = { file ->
                val extra = mapOf("root" to route.root, "hash" to route.hash, "path" to file.path)
                navigator.go(DiffRoute(route.machineId, route.root, file.path, "log.diff", extra))
            },
        )
    }
}

package dev.ccm.orrery.remote.feature.workspace.di

import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.terminal.api.TerminalRoute
import dev.ccm.orrery.remote.feature.chat.api.machineHomeRoute
import dev.ccm.orrery.remote.feature.workspace.api.MissionRoute
import dev.ccm.orrery.remote.feature.workspace.api.PaneActionsRoute
import dev.ccm.orrery.remote.feature.workspace.api.OpenPaneRoute
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceRoute
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceSlots
import dev.ccm.orrery.remote.feature.workspace.domain.PaneTarget
import dev.ccm.orrery.remote.feature.workspace.domain.paneTarget
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.ui.MissionScreen
import dev.ccm.orrery.remote.feature.workspace.ui.PaneActionsScreen
import dev.ccm.orrery.remote.feature.workspace.ui.OpenPaneScreen
import dev.ccm.orrery.remote.feature.workspace.ui.OpenPaneViewModel
import dev.ccm.orrery.remote.feature.workspace.ui.WorkspaceNav
import dev.ccm.orrery.remote.feature.workspace.ui.WorkspaceScreen
import dev.ccm.orrery.remote.feature.workspace.ui.WorkspaceViewModel
import kotlinx.coroutines.launch

fun EntryProviderScope<NavKey>.workspaceEntries(
    graph: AppGraph,
    navigator: Navigator,
    slots: WorkspaceSlots,
    onStates: () -> Unit = {},
) {
    entry<WorkspaceRoute> { route ->
        val resources = LocalContext.current.resources
        val vm: WorkspaceViewModel = viewModel(
            key = "workspace-${route.machineId}",
            factory = viewModelFactory {
                initializer {
                    WorkspaceViewModel(route.machineId, graph.workspace.source, graph.clock, { resources.getString(it) })
                }
            },
        )
        val rows by remember(route.machineId) { graph.home.switcher.rows(route.machineId) }
            .collectAsStateWithLifecycle(emptyList())
        val nav = remember(vm, navigator) {
            WorkspaceNav(
                onBack = navigator::back,
                onAddPane = { navigator.go(OpenPaneRoute(route.machineId)) },
                onOpenPane = { pane, chat -> navigator.go(paneRoute(route.machineId, pane, chat)) },
                onOpenTerminal = { terminalId ->
                    val model = (vm.ui.value.body as? UiState.Content)?.value?.model
                    val pane = model?.panes?.firstOrNull { it.terminalId == terminalId }
                    if (pane == null) {
                        vm.runner.toast(dev.ccm.orrery.remote.core.i18n.UiText.Res(dev.ccm.orrery.remote.R.string.v_not_in_workspace))
                    } else {
                        navigator.go(TerminalRoute(route.machineId, pane.key, pane.sessionId))
                    }
                },
                onSwitch = { id ->
                    graph.appScope.launch { graph.home.switcher.switchTo(id) }
                    navigator.replace(machineHomeRoute(id, graph.host.find(id)?.store?.view?.value?.chatEnabled == true))
                },
                onStates = onStates,
                onMission = { navigator.go(MissionRoute(route.machineId)) },
            )
        }
        graph.clip.Listener(route.machineId, vm.runner::toast)
        WorkspaceScreen(vm, rows, slots, nav, graph.clock::nowMillis)
    }
    entry<MissionRoute> { route ->
        val resources = LocalContext.current.resources
        val vm: WorkspaceViewModel = viewModel(
            key = "mission-${route.machineId}",
            factory = viewModelFactory {
                initializer {
                    WorkspaceViewModel(route.machineId, graph.workspace.source, graph.clock, { resources.getString(it) })
                }
            },
        )
        MissionScreen(vm, onBack = navigator::back, onOpen = { pane, chat -> navigator.go(paneRoute(route.machineId, pane, chat)) })
    }
    entry<PaneActionsRoute> { route ->
        val resources = LocalContext.current.resources
        val vm: WorkspaceViewModel = viewModel(
            key = "pane-actions-${route.machineId}",
            factory = viewModelFactory {
                initializer { WorkspaceViewModel(route.machineId, graph.workspace.source, graph.clock, { resources.getString(it) }) }
            },
        )
        PaneActionsScreen(vm, route.paneKey, onClose = navigator::back)
    }
    entry<OpenPaneRoute> { route ->
        val vm: OpenPaneViewModel = viewModel(
            key = "open-pane-${route.machineId}",
            factory = viewModelFactory { initializer { OpenPaneViewModel(route.machineId, graph.workspace.source) } },
        )
        OpenPaneScreen(vm, onClose = navigator::back)
    }
}

private fun paneRoute(machineId: String, pane: PaneInfo, chat: Boolean): NavKey = when (paneTarget(pane, chat)) {
    PaneTarget.Chat -> ChatRoute(machineId, pane.key)
    PaneTarget.Terminal -> TerminalRoute(machineId, pane.key, pane.sessionId)
}

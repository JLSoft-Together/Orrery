package dev.ccm.orrery.remote.feature.terminal.di

import dev.ccm.orrery.remote.feature.actions.api.DangerController
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.terminal.api.TerminalRoute
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSpikeRoute
import dev.ccm.orrery.remote.feature.terminal.data.AppPrefsExtraKeys
import dev.ccm.orrery.remote.feature.terminal.data.FixtureSource
import dev.ccm.orrery.remote.feature.terminal.data.ViewPrefsFontPrefs
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneInfo
import dev.ccm.orrery.remote.feature.terminal.ui.DebugPaneList
import dev.ccm.orrery.remote.feature.terminal.ui.LivePane
import dev.ccm.orrery.remote.feature.terminal.ui.TerminalPaneCallbacks
import dev.ccm.orrery.remote.feature.terminal.ui.TerminalPaneScreen
import dev.ccm.orrery.remote.feature.terminal.ui.TerminalPaneViewModel
import dev.ccm.orrery.remote.feature.terminal.ui.TerminalSpikeScreen
import dev.ccm.orrery.remote.feature.terminal.ui.TerminalSpikeViewModel
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map

@OptIn(ExperimentalCoroutinesApi::class)
fun EntryProviderScope<NavKey>.terminalEntries(graph: AppGraph, navigator: Navigator) {
    entry<TerminalSpikeRoute> {
        val app = LocalContext.current.applicationContext
        val vm: TerminalSpikeViewModel = viewModel(factory = viewModelFactory { initializer { TerminalSpikeViewModel(FixtureSource(app)::load) } })
        val live = remember {
            graph.host.all.flatMapLatest { bundles ->
                if (bundles.isEmpty()) {
                    flowOf(emptyList())
                } else {
                    combine(bundles.map { (id, b) -> b.store.view.map { v -> TerminalPaneInfo.all(v.workspace).filter { it.canAttach }.map { LivePane(id, it) } } }) { parts ->
                        parts.flatMap { it.toList() }
                    }
                }
            }
        }
        val panes by live.collectAsStateWithLifecycle(emptyList())
        TerminalSpikeScreen(vm) {
            DebugPaneList(panes, onOpen = { navigator.go(TerminalRoute(it.machineId, it.pane.key, it.pane.sessionId)) })
        }
    }
    entry<TerminalRoute> { route ->
        val module = graph.terminal
        val vm: TerminalPaneViewModel = viewModel(
            key = "${route.machineId}/${route.paneKey}",
            factory = viewModelFactory {
                initializer {
                    TerminalPaneViewModel(
                        machineId = route.machineId,
                        paneKey = route.paneKey,
                        initialSessionId = route.sessionId,
                        contexts = module.panes.context(route.machineId, route.paneKey, route.sessionId),
                        sessions = module.sessions,
                        actions = module.actions,
                        fonts = ViewPrefsFontPrefs(graph.viewPrefs),
                        cachedTail = { module.panes.cachedTail(route.machineId, route.paneKey) },
                        closeScope = module.scope,
                        keyStore = AppPrefsExtraKeys(graph.prefs, module.scope),
                        danger = DangerController(graph.dangerAuth),
                    )
                }
            },
        )
        val callbacks = remember(vm) {
            TerminalPaneCallbacks(
                onText = vm::sendText,
                onExtraKey = vm::pressKey,
                onSaveKeys = vm::saveKeys,
                onResetKeys = vm::resetKeys,
                onHardKey = vm::hardKey,
                onSubmit = vm::submitLine,
                onToggleDirect = vm::toggleDirect,
                onInputFocus = vm::onInputFocus,
                onAnswer = vm::answer,
                onSendQueued = vm::sendQueued,
                onDropQueued = vm::dropQueued,
                onOpenRead = vm::openRead,
                onCloseRead = vm::closeRead,
                onSaveFont = vm::saveFont,
                onRetryNow = { graph.host.find(route.machineId)?.connection?.retryNow() },
                onClearError = vm::clearActionError,
                onBack = navigator::back,
                quickBar = { toast ->
                    val s by vm.state.collectAsStateWithLifecycle()
                    graph.quickcmd.Bar(route.machineId, route.paneKey, null, s.context.pane.branch, s.inputEnabled, vm::sendCommand, toast, Modifier)
                },
            )
        }
        TerminalPaneScreen(vm, callbacks, graph.clock::nowMillis)
    }
}

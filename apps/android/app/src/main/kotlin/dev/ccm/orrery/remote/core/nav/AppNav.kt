package dev.ccm.orrery.remote.core.nav

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import dev.ccm.orrery.remote.feature.pairing.api.PairingRoute
import dev.ccm.orrery.remote.feature.pairing.di.pairingEntries
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.navigation3.rememberViewModelStoreNavEntryDecorator
import androidx.navigation3.runtime.entryProvider
import androidx.navigation3.runtime.rememberNavBackStack
import androidx.navigation3.runtime.rememberSaveableStateHolderNavEntryDecorator
import androidx.navigation3.ui.NavDisplay
import dev.ccm.orrery.remote.core.bootstrap.BootFailedScreen
import dev.ccm.orrery.remote.core.bootstrap.BootSplash
import dev.ccm.orrery.remote.core.bootstrap.BootState
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.feature.home.api.HomeRoute
import dev.ccm.orrery.remote.feature.needsyou.api.NeedsYouRoute
import dev.ccm.orrery.remote.feature.needsyou.di.needsYouEntries
import dev.ccm.orrery.remote.feature.update.api.UpdateRoute
import dev.ccm.orrery.remote.feature.update.di.updateEntries
import dev.ccm.orrery.remote.feature.inbox.di.inboxEntries
import dev.ccm.orrery.remote.feature.inbox.api.inboxRoute
import dev.ccm.orrery.remote.feature.home.di.homeEntries
import dev.ccm.orrery.remote.feature.migration.api.PairAgainRoute
import dev.ccm.orrery.remote.feature.migration.di.migrationEntries
import dev.ccm.orrery.remote.feature.terminal.di.terminalEntries
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceSlots
import dev.ccm.orrery.remote.feature.workspace.di.ComingSoon
import dev.ccm.orrery.remote.feature.chat.di.chatEntries
import dev.ccm.orrery.remote.feature.checklist.di.checklistEntries
import dev.ccm.orrery.remote.feature.machinestate.api.MachineStateRoute
import dev.ccm.orrery.remote.feature.machinestate.di.machineStateEntries
import dev.ccm.orrery.remote.feature.pipeline.di.pipelineEntries
import dev.ccm.orrery.remote.feature.queue.api.QueueRoute
import dev.ccm.orrery.remote.feature.queue.di.queueEntries
import dev.ccm.orrery.remote.feature.share.di.shareEntries
import dev.ccm.orrery.remote.feature.settings.di.settingsEntries
import dev.ccm.orrery.remote.feature.testdev.di.testDevEntries
import dev.ccm.orrery.remote.feature.viewers.di.viewersEntries
import dev.ccm.orrery.remote.feature.workspace.di.workspaceEntries
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R

@Composable
fun AppNav(graph: AppGraph) {
    val boot by graph.boot.flow.collectAsStateWithLifecycle()
    when (boot) {
        BootState.Starting -> BootSplash()
        is BootState.Failed -> BootFailedScreen(busy = false, onRetry = { graph.boot.retry() })
        BootState.Ready -> ReadyNav(graph)
    }
}

@Composable
private fun ReadyNav(graph: AppGraph) {
    val start = if (graph.migration.needsRepair) PairAgainRoute else HomeRoute
    val backStack = rememberNavBackStack(start)
    val navigator = remember(backStack) { Navigator(backStack) }
    val pendingPair by graph.pairing.links.pending.collectAsStateWithLifecycle()
    val lockShut by graph.lock.shut.collectAsStateWithLifecycle()
    LaunchedEffect(pendingPair, lockShut) {
        val route = pendingPair ?: return@LaunchedEffect
        if (lockShut) return@LaunchedEffect
        graph.pairing.links.consume(route)
        navigator.go(route)
    }
    val pendingShare by graph.share.inbox.pending.collectAsStateWithLifecycle()
    LaunchedEffect(pendingShare, lockShut) {
        val route = pendingShare ?: return@LaunchedEffect
        if (lockShut) return@LaunchedEffect
        graph.share.inbox.consume(route)
        navigator.go(route)
    }
    NavDisplay(
        backStack = backStack,
        onBack = { navigator.back() },
        entryDecorators = listOf(
            rememberSaveableStateHolderNavEntryDecorator(),
            rememberViewModelStoreNavEntryDecorator(),
        ),
        entryProvider = entryProvider {
            val onStates = { navigator.go(MachineStateRoute) }
            homeEntries(graph, navigator, onPair = { navigator.go(PairingRoute()) }, onStates = onStates, onOpenInbox = { navigator.go(NeedsYouRoute) }, banner = { graph.update.Banner(onOpen = { navigator.go(UpdateRoute) }) })
            updateEntries(graph, navigator)
            inboxEntries(graph, navigator)
            needsYouEntries(graph, navigator)
            workspaceEntries(graph, navigator, slots = workspaceSlots(graph, navigator), onStates = onStates)
            chatEntries(graph, navigator, onStates = onStates)
            queueEntries(graph, navigator)
            machineStateEntries(graph, navigator)
            pipelineEntries(graph, navigator)
            viewersEntries(graph, navigator)
            checklistEntries(graph, navigator)
            shareEntries(graph.share, navigator)
            testDevEntries(graph.testDev, navigator)
            settingsEntries(graph)
            migrationEntries(
                graph,
                onPairAgain = { navigator.replace(PairingRoute()) },
                onLater = { navigator.replace(HomeRoute) },
            )
            pairingEntries(graph.pairing, onClose = { navigator.back() }, onPaired = { navigator.back() })
            terminalEntries(graph, navigator)
        },
    )
    graph.deepLink.Host(lockShut, navigator)
    ConfirmHost(graph.host, graph.clock::nowMillis)
}

private fun workspaceSlots(graph: AppGraph, navigator: Navigator) = WorkspaceSlots(
    monitor = { machineId, onOpen -> graph.monitor.Tab(machineId, onOpen, topBar = true) },
    inbox = { machineId ->
        graph.inbox.Machine(
            machineId,
            onOpen = { navigator.go(inboxRoute(it)) },
            actions = { graph.queue.OpenButton(machineId, onOpen = { navigator.go(QueueRoute(machineId)) }) },
        )
    },
    settings = { machineId -> graph.settings.Body(machineId) },
)

package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.feature.actions.api.StopPromptHost
import dev.ccm.orrery.remote.feature.home.api.SwitchRow
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceSlots
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.remote.link.LinkStatus

class WorkspaceNav(
    val onBack: () -> Unit,
    val onAddPane: () -> Unit,
    val onOpenPane: (PaneInfo, Boolean) -> Unit,
    val onOpenTerminal: (String) -> Unit,
    val onSwitch: (String) -> Unit,
    val onStates: () -> Unit,
    val onMission: () -> Unit,
)

@Composable
fun WorkspaceScreen(
    vm: WorkspaceViewModel,
    rows: List<SwitchRow>,
    slots: WorkspaceSlots,
    nav: WorkspaceNav,
    nowMillis: () -> Long,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.runner.toasts, snack)
    val status = ui.link.status
    if (status == LinkStatus.Revoked || status == LinkStatus.ProtoTooOld) {
        GateScreen(status, onBack = nav.onBack, onRemove = { vm.forget(nav.onBack) }, modifier = modifier)
        return
    }
    val handlers = remember(vm) {
        PaneActionHandlers(vm::renameTab, vm::renameSession, vm::move, vm::reopen, vm::compact, vm::close, vm::stop)
    }
    val actions = remember(vm, nav, handlers) {
        WorkspaceTabActions(
            onSelectTab = vm::selectTab,
            onSelectPane = vm::selectPane,
            onToggleGrid = vm::toggleGrid,
            onAddPane = { if (vm.runner.requireFull()) nav.onAddPane() },
            onRetryNow = vm::retry,
            onRetry = vm::retry,
            onRefresh = { vm.refresh() },
            onOpen = { pane -> nav.onOpenPane(pane, vm.ui.value.chatEnabled) },
            onSwitch = nav.onSwitch,
            onStates = nav.onStates,
            onMission = nav.onMission,
            handlers = handlers,
            headerAction = { slots.headerAction(vm.machineId) },
        )
    }
    Box(modifier.fillMaxSize()) {
        WorkspaceShell(vm.machineId, ui, slots, nav.onOpenTerminal) {
            WorkspaceTab(ui, rows, nowMillis, actions)
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
        ConfirmAskDialog(ui.confirms, nowMillis) { cid, ok, done -> vm.answerConfirm(cid, ok, done) }
        StopPromptHost(vm.stopper)
    }
}


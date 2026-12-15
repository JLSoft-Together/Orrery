package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.StateHost
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.workspace.domain.PaneFacts
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo

class MissionActions(
    val onRetry: () -> Unit,
    val onOpen: (PaneInfo) -> Unit,
    val handlers: PaneActionHandlers,
)

@Composable
fun MissionBody(
    ui: WorkspaceUi,
    actions: MissionActions,
    modifier: Modifier = Modifier,
    tabKey: String? = null,
) {
    var target by remember { mutableStateOf<ActionTarget?>(null) }
    StateHost(
        state = ui.body,
        onRetry = actions.onRetry,
        modifier = modifier.fillMaxSize(),
        loading = { WorkspaceSkeleton(grid = true) },
    ) { content ->
        val entries = content.model.tabs
            .filter { tabKey == null || it.key == tabKey }
            .flatMap { tab -> tab.panes.map { tab to it } }
        MissionGrid(
            entries = entries,
            facts = content.facts,
            showTabCaption = tabKey == null,
            onOpen = { _, pane -> actions.onOpen(pane) },
            onActions = { tab, pane -> target = ActionTarget(tab, pane) },
        )
    }
    val current = target
    val loaded = (ui.body as? UiState.Content)?.value
    if (current != null && loaded != null) {
        PaneActionsHost(
            target = current,
            model = loaded.model,
            facts = current.pane.terminalId?.let { loaded.facts[it] } ?: PaneFacts.None,
            full = ui.canFull,
            handlers = actions.handlers,
            onDismiss = { target = null },
        )
    }
}

@Composable
fun MissionScreen(
    vm: WorkspaceViewModel,
    onBack: () -> Unit,
    onOpen: (PaneInfo, Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.runner.toasts, snack)
    val handlers = remember(vm) {
        PaneActionHandlers(vm::renameTab, vm::renameSession, vm::move, vm::reopen, vm::compact, vm::close)
    }
    val actions = remember(vm, handlers) {
        MissionActions(vm::retry, { pane -> onOpen(pane, vm.ui.value.chatEnabled) }, handlers)
    }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize().statusBarsPadding()) {
            OrreryTopBar(title = stringResource(R.string.mission_control), onBack = onBack, backDescription = stringResource(R.string.back))
            MissionBody(ui, actions, Modifier.weight(1f))
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

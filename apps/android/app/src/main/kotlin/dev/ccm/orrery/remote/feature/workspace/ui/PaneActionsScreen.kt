package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.actions.api.StopPromptHost
import dev.ccm.orrery.remote.feature.workspace.domain.PaneFacts
import kotlinx.coroutines.delay

private const val STOP_GRACE_MILLIS = 1_500L

@Composable
fun PaneActionsScreen(vm: WorkspaceViewModel, paneKey: String, onClose: () -> Unit, modifier: Modifier = Modifier) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val promptOpen by vm.stopper.prompt.request.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.runner.toasts, snack)
    var stopPicked by remember { mutableStateOf(false) }
    var sawPrompt by remember { mutableStateOf(false) }
    val handlers = remember(vm) {
        PaneActionHandlers(vm::renameTab, vm::renameSession, vm::move, vm::reopen, vm::compact, vm::close) { pane ->
            stopPicked = true
            vm.stop(pane)
        }
    }
    val loaded = (ui.body as? UiState.Content)?.value
    val tab = loaded?.model?.tabOfPane(paneKey)
    val pane = tab?.pane(paneKey)
    LaunchedEffect(loaded != null, pane == null) { if (loaded != null && pane == null) onClose() }
    LaunchedEffect(promptOpen) {
        if (promptOpen != null) sawPrompt = true else if (sawPrompt) onClose()
    }
    LaunchedEffect(stopPicked) {
        if (stopPicked) {
            delay(STOP_GRACE_MILLIS)
            if (!sawPrompt) onClose()
        }
    }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        if (loaded != null && tab != null && pane != null && !stopPicked) {
            PaneActionsHost(
                target = ActionTarget(tab, pane),
                model = loaded.model,
                facts = pane.terminalId?.let { loaded.facts[it] } ?: PaneFacts.None,
                full = ui.canFull,
                handlers = handlers,
                onDismiss = { if (!stopPicked) onClose() },
                chat = ui.role.canChat,
            )
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
        StopPromptHost(vm.stopper)
    }
}

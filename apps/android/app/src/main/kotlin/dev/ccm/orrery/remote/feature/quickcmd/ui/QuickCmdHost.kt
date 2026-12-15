package dev.ccm.orrery.remote.feature.quickcmd.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.prompts.api.CommandActionsSheet
import dev.ccm.orrery.remote.feature.prompts.api.CommandDeleteDialog
import dev.ccm.orrery.remote.feature.prompts.api.CommandEditorSheet
import dev.ccm.orrery.remote.feature.prompts.api.PromptsViewModel
import dev.ccm.orrery.remote.feature.prompts.api.SavedPrompt
import dev.ccm.orrery.remote.feature.prompts.api.showable
import dev.ccm.orrery.remote.feature.quickcmd.domain.prunePins
import dev.ccm.orrery.remote.feature.quickcmd.domain.quickCommands

private sealed interface Panel {
    data object None : Panel

    data object All : Panel

    data class Editor(val command: SavedPrompt?) : Panel

    data class Actions(val command: SavedPrompt) : Panel

    data class Delete(val command: SavedPrompt) : Panel
}

@Composable
fun QuickCmdHost(
    prompts: PromptsViewModel,
    quick: QuickCmdViewModel,
    root: String?,
    branch: String?,
    enabled: Boolean,
    onRun: (String) -> Boolean,
    onToast: (UiText) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by prompts.ui.collectAsStateWithLifecycle()
    val pins by quick.pins.collectAsStateWithLifecycle()
    val ask by quick.ask.collectAsStateWithLifecycle()
    val send by rememberUpdatedState(onRun)
    val toast by rememberUpdatedState(onToast)
    var panel by remember { mutableStateOf<Panel>(Panel.None) }
    LaunchedEffect(branch) { quick.setBranch(branch) }
    LaunchedEffect(prompts) { prompts.runner.toasts.collect { toast(it.text) } }
    if (!ui.showable()) return
    val commands = quickCommands(ui.list.items)
    val live = prunePins(pins, commands)
    val run: (SavedPrompt) -> Unit = { command -> quick.prepare(command)?.let { send(it) } }
    QuickBar(commands, live, enabled, QuickBarActions(onRun = run, onOpenAll = { panel = Panel.All }), modifier)
    when (val current = panel) {
        Panel.None -> Unit
        Panel.All -> QuickSheet(
            commands = commands,
            pins = live,
            enabled = enabled,
            actions = QuickSheetActions(
                onRun = { command ->
                    panel = Panel.None
                    run(command)
                },
                onPin = { quick.togglePin(it.id) },
                onMore = { if (prompts.requireWrite()) panel = Panel.Actions(it) },
                onAdd = { if (prompts.requireWrite()) panel = Panel.Editor(null) },
                onDismiss = { panel = Panel.None },
            ),
        )
        is Panel.Editor -> CommandEditorSheet(
            prompt = current.command,
            root = root,
            prompts = prompts,
            onDismiss = { panel = Panel.All },
        )
        is Panel.Actions -> CommandActionsSheet(
            prompt = current.command,
            onEdit = { panel = Panel.Editor(current.command) },
            onDelete = { panel = Panel.Delete(current.command) },
            onDismiss = { panel = Panel.All },
        )
        is Panel.Delete -> CommandDeleteDialog(
            onConfirm = {
                panel = Panel.All
                prompts.delete(current.command.id)
            },
            onDismiss = { panel = Panel.All },
        )
    }
    ask?.let { pending ->
        QuickAskDialog(
            ask = pending,
            onFill = quick::fill,
            onSend = { quick.confirmAsk()?.let { send(it) } },
            onDismiss = quick::cancelAsk,
        )
    }
}

package dev.ccm.orrery.remote.feature.actions.api

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.feature.actions.ui.DangerConfirmDialog
import dev.ccm.orrery.remote.feature.actions.ui.MenuChoiceRow
import dev.ccm.orrery.remote.feature.actions.ui.MenuUndoToast
import dev.ccm.orrery.remote.feature.actions.ui.StopPromptDialog
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem

@Composable
fun StopPromptHost(controller: StopController) {
    val target by controller.prompt.request.collectAsStateWithLifecycle()
    val current = target ?: return
    StopPromptDialog(
        paneTitle = current.title,
        onConfirm = { controller.prompt.answer(true) },
        onDismiss = { controller.prompt.answer(false) },
    )
}

@Composable
fun DangerConfirmHost(controller: DangerController) {
    val ask by controller.prompt.request.collectAsStateWithLifecycle()
    val current = ask ?: return
    DangerConfirmDialog(
        text = current.text,
        rule = current.rule,
        onConfirm = { controller.prompt.answer(true) },
        onDismiss = { controller.prompt.answer(false) },
    )
}

@Composable
fun MenuUndoHost(answerer: MenuAnswerer, modifier: Modifier = Modifier) {
    val text by answerer.undo.request.collectAsStateWithLifecycle()
    val current = text ?: return
    MenuUndoToast(message = current.asString(), onUndo = { answerer.undo.answer(true) }, modifier = modifier)
}

@Composable
fun MenuChoices(menu: RemoteMenu, enabled: Boolean, onPick: (RemoteMenuItem) -> Unit, modifier: Modifier = Modifier) {
    MenuChoiceRow(menu, enabled, onPick, modifier)
}

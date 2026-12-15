package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DriveFileMove
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material.icons.outlined.DriveFileRenameOutline
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.outlined.Undo
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Compress
import androidx.compose.material.icons.rounded.StopCircle
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.quantityResource
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.NameDialog
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.workspace.domain.MAX_SESSION_ALIAS
import dev.ccm.orrery.remote.feature.workspace.domain.MAX_TAB_NAME
import dev.ccm.orrery.remote.feature.workspace.domain.PaneAction
import dev.ccm.orrery.remote.feature.workspace.domain.PaneFacts
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo
import dev.ccm.orrery.remote.feature.workspace.domain.WorkspaceModel
import dev.ccm.orrery.remote.feature.workspace.domain.actionItems

class PaneActionHandlers(
    val renameTab: (TabInfo, String) -> Unit,
    val renameSession: (String, String) -> Unit,
    val move: (PaneInfo, String) -> Unit,
    val reopen: () -> Unit,
    val compact: (PaneInfo) -> Unit,
    val close: (PaneInfo) -> Unit,
    val stop: (PaneInfo) -> Unit = {},
)

data class ActionTarget(val tab: TabInfo, val pane: PaneInfo)

private enum class Step { Menu, RenameTab, RenameSession, Move, Compact, Close }

@Composable
fun PaneActionsHost(
    target: ActionTarget,
    model: WorkspaceModel,
    facts: PaneFacts,
    full: Boolean,
    handlers: PaneActionHandlers,
    onDismiss: () -> Unit,
    chat: Boolean = full,
) {
    var step by remember(target) { mutableStateOf(Step.Menu) }
    val tab = target.tab
    val pane = target.pane
    when (step) {
        Step.Menu -> ActionsMenu(target, model, full, chat, onDismiss) { action ->
            when (action) {
                PaneAction.Stop -> {
                    handlers.stop(pane)
                    onDismiss()
                }
                PaneAction.RenameTab -> step = Step.RenameTab
                PaneAction.RenameSession -> step = Step.RenameSession
                PaneAction.Move -> step = Step.Move
                PaneAction.Compact -> step = Step.Compact
                PaneAction.Close -> step = Step.Close
                PaneAction.Reopen -> {
                    handlers.reopen()
                    onDismiss()
                }
            }
        }
        Step.RenameTab -> NameDialog(
            title = stringResource(R.string.rename_tab),
            initial = tab.name.orEmpty(),
            maxLength = MAX_TAB_NAME,
            hint = stringResource(R.string.rename_hint),
            onSubmit = { handlers.renameTab(tab, it); onDismiss() },
            onDismiss = onDismiss,
        )
        Step.RenameSession -> NameDialog(
            title = stringResource(R.string.rename_session),
            initial = facts.alias.orEmpty(),
            maxLength = MAX_SESSION_ALIAS,
            hint = stringResource(R.string.rename_session_hint),
            onSubmit = { value -> pane.terminalId?.let { handlers.renameSession(it, value) }; onDismiss() },
            onDismiss = onDismiss,
        )
        Step.Move -> MoveSheet(model.tabs.filter { it.key != tab.key }, onPick = { handlers.move(pane, it); onDismiss() }, onDismiss = onDismiss)
        Step.Compact -> ConfirmDialog(
            title = stringResource(R.string.compact_title),
            body = stringResource(R.string.compact_body),
            confirmLabel = stringResource(R.string.compact),
            cancelLabel = stringResource(R.string.cancel),
            onConfirm = { handlers.compact(pane); onDismiss() },
            onDismiss = onDismiss,
        )
        Step.Close -> ConfirmDialog(
            title = stringResource(R.string.close_pane_title, pane.title),
            body = stringResource(R.string.close_pane_body),
            confirmLabel = stringResource(R.string.close_pane),
            cancelLabel = stringResource(R.string.cancel),
            onConfirm = { handlers.close(pane); onDismiss() },
            onDismiss = onDismiss,
            danger = true,
        )
    }
}

@Composable
private fun ActionsMenu(target: ActionTarget, model: WorkspaceModel, full: Boolean, chat: Boolean, onDismiss: () -> Unit, onPick: (PaneAction) -> Unit) {
    OrreryBottomSheet(onDismiss = onDismiss) {
        ActionsList(target, model, full, chat, onPick)
    }
}

@Composable
internal fun ActionsList(target: ActionTarget, model: WorkspaceModel, full: Boolean, chat: Boolean = full, onPick: (PaneAction) -> Unit) {
    Column(Modifier.padding(horizontal = Orrery.shape.pad), verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap)) {
        Text(target.pane.title, style = Orrery.type.title, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text(
            if (full) target.tab.displayName else stringResource(R.string.role_need_full),
            style = Orrery.type.caption,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
        Spacer(Modifier.height(4.dp))
        for (item in actionItems(target.pane, model, full, chat)) {
            val (icon, title, danger) = presentation(item.action, model.closedCount)
            ListRow(
                title = title,
                leading = { Icon(icon, contentDescription = null, tint = if (danger) Orrery.colors.error else Orrery.colors.inkMuted) },
                danger = danger,
                enabled = item.enabled,
                onClick = { onPick(item.action) },
                modifier = Modifier.testTag("action-${item.action.name.lowercase()}"),
            )
        }
        Spacer(Modifier.height(12.dp))
    }
}

private data class Presentation(val icon: ImageVector, val title: String, val danger: Boolean)

@Composable
private fun presentation(action: PaneAction, closed: Int): Presentation = when (action) {
    PaneAction.Stop -> Presentation(Icons.Rounded.StopCircle, stringResource(R.string.push_action_stop), false)
    PaneAction.RenameTab -> Presentation(Icons.Outlined.Edit, stringResource(R.string.rename_tab), false)
    PaneAction.RenameSession -> Presentation(Icons.Outlined.DriveFileRenameOutline, stringResource(R.string.rename_session), false)
    PaneAction.Move -> Presentation(Icons.Outlined.DriveFileMove, stringResource(R.string.move_pane), false)
    PaneAction.Reopen -> Presentation(Icons.Outlined.Undo, reopenText(closed), false)
    PaneAction.Compact -> Presentation(Icons.Rounded.Compress, stringResource(R.string.compact), false)
    PaneAction.Close -> Presentation(Icons.Rounded.Close, stringResource(R.string.close_pane), true)
}

@Composable
fun reopenText(closed: Int): String = quantityResource(R.plurals.reopen_pane, closed, R.string.reopen_pane_zero)

@Composable
private fun MoveSheet(tabs: List<TabInfo>, onPick: (String) -> Unit, onDismiss: () -> Unit) {
    OrreryBottomSheet(onDismiss = onDismiss) {
        Column(Modifier.padding(horizontal = Orrery.shape.pad), verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap)) {
            Text(stringResource(R.string.move_pane), style = Orrery.type.title, modifier = Modifier.padding(bottom = 4.dp))
            for (tab in tabs) {
                ListRow(
                    title = tab.displayName,
                    leading = { Icon(Icons.Outlined.Folder, contentDescription = null, tint = Orrery.colors.inkMuted) },
                    onClick = { onPick(tab.key) },
                    modifier = Modifier.testTag("move-${tab.key}"),
                )
            }
            Spacer(Modifier.height(12.dp))
        }
    }
}

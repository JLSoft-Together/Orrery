package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ViewCarousel
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.StateHost
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.kit.ViewModeButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.home.api.MachineSwitchChip
import dev.ccm.orrery.remote.feature.home.api.MachineSwitchSheet
import dev.ccm.orrery.remote.feature.home.api.SwitchRow
import dev.ccm.orrery.remote.feature.workspace.domain.PaneFacts
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo

class WorkspaceTabActions(
    val onSelectTab: (String) -> Unit,
    val onSelectPane: (String) -> Unit,
    val onToggleGrid: () -> Unit,
    val onAddPane: () -> Unit,
    val onRetryNow: () -> Unit,
    val onRetry: () -> Unit,
    val onRefresh: suspend () -> Unit,
    val onOpen: (PaneInfo) -> Unit,
    val onSwitch: (String) -> Unit,
    val onStates: () -> Unit,
    val onMission: () -> Unit,
    val handlers: PaneActionHandlers,
    val headerAction: @Composable () -> Unit = {},
)

@Composable
fun WorkspaceTab(
    ui: WorkspaceUi,
    rows: List<SwitchRow>,
    nowMillis: () -> Long,
    actions: WorkspaceTabActions,
    modifier: Modifier = Modifier,
) {
    var switchOpen by rememberSaveable { mutableStateOf(false) }
    var target by remember { mutableStateOf<ActionTarget?>(null) }
    val colors = Orrery.colors
    BoxWithConstraints(modifier.fillMaxSize().background(colors.canvas)) {
        val wide = maxWidth >= ListDetailMinWidth
        Column(Modifier.fillMaxSize().statusBarsPadding()) {
            WorkspaceHeader(ui, rows, wide, actions, onSwitchOpen = { switchOpen = true })
            OfflineNotice(ui.shownLink, ui.updatedAt, nowMillis, actions.onRetryNow)
            StateHost(
                state = ui.body,
                onRetry = actions.onRetry,
                modifier = Modifier.weight(1f),
                loading = { WorkspaceSkeleton(grid = ui.grid && !wide) },
            ) { content ->
                TabsBody(content, ui, wide, actions, onActions = { tab, pane -> target = ActionTarget(tab, pane) })
            }
        }
    }
    if (switchOpen) {
        MachineSwitchSheet(
            rows = rows,
            onPick = { switchOpen = false; actions.onSwitch(it) },
            onStates = { switchOpen = false; actions.onStates() },
            onDismiss = { switchOpen = false },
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
            chat = ui.role.canChat,
        )
    }
}

@Composable
private fun TabsBody(
    content: TabsContent,
    ui: WorkspaceUi,
    wide: Boolean,
    actions: WorkspaceTabActions,
    onActions: (TabInfo, PaneInfo) -> Unit,
) {
    Column(Modifier.fillMaxSize()) {
        TabStrip(content.model.tabs, selected = content.tab.key, onSelect = { actions.onSelectTab(it.key) }, onAdd = actions.onAddPane)
        val tab = content.tab
        when {
            wide -> WorkspaceListDetail(
                tab = tab,
                paneKey = content.paneKey,
                facts = content.facts,
                onSelectPane = actions.onSelectPane,
                onOpen = actions.onOpen,
                onActions = { onActions(tab, it) },
            )
            ui.grid -> MissionGrid(
                entries = tab.panes.map { tab to it },
                facts = content.facts,
                showTabCaption = false,
                onOpen = { _, pane -> actions.onOpen(pane) },
                onActions = onActions,
            )
            else -> SinglePane(
                tab = tab,
                paneKey = content.paneKey,
                facts = content.facts,
                onSelectPane = actions.onSelectPane,
                onOpen = actions.onOpen,
                onActions = { onActions(tab, it) },
                onRefresh = actions.onRefresh,
            )
        }
    }
}

@Composable
private fun WorkspaceHeader(ui: WorkspaceUi, rows: List<SwitchRow>, wide: Boolean, actions: WorkspaceTabActions, onSwitchOpen: () -> Unit) {
    var menuOpen by remember { mutableStateOf(false) }
    Row(Modifier.padding(start = 20.dp, top = 12.dp, end = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
            if (rows.isNotEmpty()) {
                MachineSwitchChip(rows, onClick = onSwitchOpen)
            } else {
                Text(ui.machineName, style = Orrery.type.title, maxLines = 1)
            }
        }
        actions.headerAction()
        if (!wide) {
            ViewModeButton(
                alternate = ui.grid,
                primaryIcon = Icons.Rounded.GridView,
                alternateIcon = Icons.Outlined.ViewCarousel,
                contentDescription = stringResource(if (ui.grid) R.string.view_mode_to_single else R.string.view_mode_to_grid),
                onClick = actions.onToggleGrid,
                modifier = Modifier.testTag("workspace-view-mode"),
            )
        }
        OrreryIconButton(
            icon = Icons.Rounded.Add,
            contentDescription = stringResource(if (ui.canFull) R.string.open_pane else R.string.role_need_full),
            onClick = actions.onAddPane,
            enabled = ui.canFull,
            modifier = Modifier.testTag("workspace-add"),
        )
        OrreryIconButton(
            icon = Icons.Rounded.MoreVert,
            contentDescription = stringResource(R.string.more),
            onClick = { menuOpen = true },
            modifier = Modifier.testTag("workspace-more"),
        )
        DropdownMenu(expanded = menuOpen, onDismissRequest = { menuOpen = false }) {
            DropdownMenuItem(
                text = { Text(stringResource(R.string.mission_control)) },
                onClick = { menuOpen = false; actions.onMission() },
                modifier = Modifier.testTag("workspace-mission"),
            )
            DropdownMenuItem(
                text = { Text(reopenText(ui.closedCount)) },
                enabled = ui.canFull && ui.closedCount > 0 && ui.online,
                onClick = { menuOpen = false; actions.handlers.reopen() },
                modifier = Modifier.testTag("workspace-reopen"),
            )
        }
    }
}

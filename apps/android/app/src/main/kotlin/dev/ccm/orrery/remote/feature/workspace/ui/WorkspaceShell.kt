package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Inbox
import androidx.compose.material.icons.outlined.Public
import androidx.compose.material.icons.outlined.SpaceDashboard
import androidx.compose.material.icons.rounded.Inbox
import androidx.compose.material.icons.rounded.Public
import androidx.compose.material.icons.rounded.SpaceDashboard
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.NavTab
import dev.ccm.orrery.remote.core.kit.OrreryNavSuite
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceSlots

@Composable
fun WorkspaceShell(
    machineId: String,
    ui: WorkspaceUi,
    slots: WorkspaceSlots,
    onOpenTerminal: (String) -> Unit,
    modifier: Modifier = Modifier,
    workspace: @Composable () -> Unit,
) {
    var index by rememberSaveable { mutableIntStateOf(0) }
    val holder = rememberSaveableStateHolder()
    val tabs = listOf(
        NavTab("workspace", Icons.Outlined.SpaceDashboard, Icons.Rounded.SpaceDashboard, stringResource(R.string.nav_workspace)),
        NavTab("monitor", Icons.Outlined.Public, Icons.Rounded.Public, stringResource(R.string.v_monitor), badge = ui.needsCount),
        NavTab("inbox", Icons.Outlined.Inbox, Icons.Rounded.Inbox, stringResource(R.string.inbox), badge = ui.inboxCount),
        NavTab("settings", Icons.Rounded.Tune, Icons.Rounded.Tune, stringResource(R.string.nav_settings), dot = slots.settingsDot),
    )
    OrreryNavSuite(tabs = tabs, selected = index, onSelect = { index = it }, modifier = modifier) {
        Box(Modifier.fillMaxSize()) {
            holder.SaveableStateProvider(tabs[index].id) {
                when (index) {
                    0 -> workspace()
                    1 -> slots.monitor(machineId, onOpenTerminal)
                    2 -> slots.inbox(machineId)
                    else -> slots.settings(machineId)
                }
            }
        }
    }
}

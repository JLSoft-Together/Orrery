package dev.ccm.orrery.remote.feature.workspace.api

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable

@Immutable
class WorkspaceSlots(
    val monitor: @Composable (machineId: String, onOpenTerminal: (terminalId: String) -> Unit) -> Unit,
    val inbox: @Composable (machineId: String) -> Unit,
    val settings: @Composable (machineId: String) -> Unit,
    val settingsDot: Boolean = false,
    val headerAction: @Composable (machineId: String) -> Unit = {},
)

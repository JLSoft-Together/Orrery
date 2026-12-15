package dev.ccm.orrery.remote.feature.workspace.data

import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.Flow

data class WorkspaceFeed(val machineName: String, val link: LinkState, val view: MachineView)

interface WorkspaceSource {
    fun feed(machineId: String): Flow<WorkspaceFeed>

    fun commands(machineId: String): MachineCommands

    fun retry(machineId: String)

    suspend fun resync(machineId: String)

    suspend fun answerConfirm(machineId: String, cid: String, ok: Boolean)

    suspend fun forget(machineId: String)

    fun lastTab(machineId: String): Flow<String?>

    suspend fun rememberTab(machineId: String, tabKey: String)

    val gridMode: Flow<Boolean>

    suspend fun setGridMode(grid: Boolean)
}

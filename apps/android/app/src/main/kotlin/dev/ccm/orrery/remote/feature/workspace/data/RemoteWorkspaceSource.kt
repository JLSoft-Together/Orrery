package dev.ccm.orrery.remote.feature.workspace.data

import dev.ccm.orrery.remote.core.prefs.ViewMode
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.remote.command.HostCommands
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteWorkspaceSource(
    private val host: RemoteHost,
    private val machines: MachineRepository,
    private val prefs: WorkspacePrefs,
    private val viewPrefs: ViewPrefsRepository,
    private val hostCommands: HostCommands = HostCommands(host),
) : WorkspaceSource {
    override fun feed(machineId: String): Flow<WorkspaceFeed> {
        val name = machines.flow.map { list -> list.firstOrNull { it.id == machineId }?.displayName.orEmpty() }.distinctUntilChanged()
        val link = host.all.flatMapLatest { it[machineId]?.connection?.states ?: flowOf(LinkState()) }
        val view = host.all.flatMapLatest { it[machineId]?.store?.view ?: flowOf(MachineView()) }
        return combine(name, link, view) { n, l, v -> WorkspaceFeed(n, l, v) }
    }

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)

    override fun retry(machineId: String) {
        host.find(machineId)?.connection?.retryNow()
    }

    override suspend fun resync(machineId: String) {
        host.find(machineId)?.store?.resync()
    }

    override suspend fun answerConfirm(machineId: String, cid: String, ok: Boolean) {
        host.find(machineId)?.store?.answerConfirm(cid, ok)
    }

    override suspend fun forget(machineId: String) = host.forget(machineId)

    override fun lastTab(machineId: String): Flow<String?> = prefs.lastTab(machineId)

    override suspend fun rememberTab(machineId: String, tabKey: String) = prefs.setLastTab(machineId, tabKey)

    override val gridMode: Flow<Boolean> = viewPrefs.prefs.map { it.workspace == ViewMode.Alternate }.distinctUntilChanged()

    override suspend fun setGridMode(grid: Boolean) = viewPrefs.toggleWorkspace()
}

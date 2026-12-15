package dev.ccm.orrery.remote.feature.checklist.data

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

data class ChecklistFeed(val machineName: String, val link: LinkState, val view: MachineView)

interface ChecklistSource {
    fun feed(machineId: String): Flow<ChecklistFeed>

    fun commands(machineId: String): MachineCommands
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteChecklistSource(
    private val host: RemoteHost,
    private val machines: MachineRepository,
    private val hostCommands: HostCommands = HostCommands(host),
) : ChecklistSource {
    override fun feed(machineId: String): Flow<ChecklistFeed> {
        val name = machines.flow.map { list -> list.firstOrNull { it.id == machineId }?.displayName.orEmpty() }.distinctUntilChanged()
        val link = host.all.flatMapLatest { it[machineId]?.connection?.states ?: flowOf(LinkState()) }
        val view = host.all.flatMapLatest { it[machineId]?.store?.view ?: flowOf(MachineView()) }
        return combine(name, link, view) { n, l, v -> ChecklistFeed(n, l, v) }
    }

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)
}

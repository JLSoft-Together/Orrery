package dev.ccm.orrery.remote.feature.chat.data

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
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonObject

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteChatSource(
    private val host: RemoteHost,
    private val machines: MachineRepository,
    private val hostCommands: HostCommands = HostCommands(host),
) : ChatSource {
    override fun feed(machineId: String): Flow<ChatFeed> {
        val name = machines.flow.map { list -> list.firstOrNull { it.id == machineId }?.displayName.orEmpty() }.distinctUntilChanged()
        val link = host.all.flatMapLatest { it[machineId]?.connection?.states ?: flowOf(LinkState()) }
        val view = host.all.flatMapLatest { it[machineId]?.store?.view ?: flowOf(MachineView()) }
        return combine(name, link, view) { n, l, v -> ChatFeed(n, l, v) }
    }

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)

    override fun events(machineId: String): Flow<JsonObject> =
        host.all.map { it[machineId]?.connection }.distinctUntilChanged().flatMapLatest { it?.events ?: emptyFlow() }

    override fun retry(machineId: String) {
        host.find(machineId)?.connection?.retryNow()
    }
}

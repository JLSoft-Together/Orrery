package dev.ccm.orrery.remote.feature.outbox.data

import dev.ccm.orrery.remote.remote.command.HostCommands
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.serialization.json.JsonObject

data class OutboxFeed(
    val ready: Boolean = false,
    val role: DeviceRole = DeviceRole.View,
    val workspace: JsonObject? = null,
)

interface OutboxSource {
    fun feed(machineId: String): Flow<OutboxFeed>

    fun commands(machineId: String): MachineCommands
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteOutboxSource(
    private val host: RemoteHost,
    private val hostCommands: HostCommands = HostCommands(host),
) : OutboxSource {
    override fun feed(machineId: String): Flow<OutboxFeed> {
        val link = host.all.flatMapLatest { it[machineId]?.connection?.states ?: flowOf(LinkState()) }
        val view = host.all.flatMapLatest { it[machineId]?.store?.view ?: flowOf(dev.ccm.orrery.remote.remote.store.MachineView()) }
        return combine(link, view) { l, v -> OutboxFeed(l.isReady, v.role, v.workspace) }
    }

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)
}

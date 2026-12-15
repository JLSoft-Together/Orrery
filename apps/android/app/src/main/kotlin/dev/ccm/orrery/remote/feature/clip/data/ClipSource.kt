package dev.ccm.orrery.remote.feature.clip.data

import dev.ccm.orrery.remote.remote.command.HostCommands
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonObject

interface ClipSource {
    fun view(machineId: String): Flow<MachineView>

    fun commands(machineId: String): MachineCommands

    fun events(machineId: String): Flow<JsonObject>
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteClipSource(
    private val host: RemoteHost,
    private val hostCommands: HostCommands = HostCommands(host),
) : ClipSource {
    override fun view(machineId: String): Flow<MachineView> =
        host.all.flatMapLatest { it[machineId]?.store?.view ?: flowOf(MachineView()) }

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)

    override fun events(machineId: String): Flow<JsonObject> =
        host.all.map { it[machineId]?.connection }.distinctUntilChanged().flatMapLatest { it?.events ?: emptyFlow() }
}

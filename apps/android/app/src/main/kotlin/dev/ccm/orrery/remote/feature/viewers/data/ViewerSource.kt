package dev.ccm.orrery.remote.feature.viewers.data

import dev.ccm.orrery.remote.remote.command.HostCommands
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.store.MachineView
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonObject

interface ViewerSource {
    fun api(machineId: String): ViewerApi

    fun view(machineId: String): Flow<MachineView>
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteViewerSource(
    private val host: RemoteHost,
    private val scope: CoroutineScope,
    private val hostCommands: HostCommands = HostCommands(host),
) : ViewerSource {
    private val apis = ConcurrentHashMap<String, ViewerApi>()

    override fun api(machineId: String): ViewerApi = apis.getOrPut(machineId) { ViewerApi(hostCommands.of(machineId), events(machineId), scope) }

    override fun view(machineId: String): Flow<MachineView> =
        host.all.flatMapLatest { it[machineId]?.store?.view ?: flowOf(MachineView()) }

    private fun events(machineId: String): Flow<JsonObject> =
        host.all.map { it[machineId]?.connection }.distinctUntilChanged().flatMapLatest { it?.events ?: emptyFlow() }
}

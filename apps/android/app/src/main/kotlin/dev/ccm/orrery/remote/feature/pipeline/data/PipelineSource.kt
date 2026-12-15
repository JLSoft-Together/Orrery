package dev.ccm.orrery.remote.feature.pipeline.data

import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.HostCommands
import dev.ccm.orrery.remote.remote.command.JsonFetch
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

data class PipelineFeed(val machineName: String = "", val link: LinkState = LinkState(), val view: MachineView = MachineView())

interface PipelineSource {
    fun feed(machineId: String): Flow<PipelineFeed>

    fun commands(machineId: String): MachineCommands

    suspend fun fetchPipeline(machineId: String): CommandResult
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemotePipelineSource(
    private val host: RemoteHost,
    private val machines: MachineRepository,
    private val fetch: JsonFetch,
    private val hostCommands: HostCommands = HostCommands(host),
) : PipelineSource {
    override fun feed(machineId: String): Flow<PipelineFeed> {
        val name = machines.flow.map { list -> list.firstOrNull { it.id == machineId }?.displayName.orEmpty() }.distinctUntilChanged()
        val link = host.all.flatMapLatest { it[machineId]?.connection?.states ?: flowOf(LinkState()) }
        val view = host.all.flatMapLatest { it[machineId]?.store?.view ?: flowOf(MachineView()) }
        return combine(name, link, view) { n, l, v -> PipelineFeed(n, l, v) }
    }

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)

    override suspend fun fetchPipeline(machineId: String): CommandResult = fetch.get(machineId, "pipeline.get")
}

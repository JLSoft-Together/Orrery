package dev.ccm.orrery.remote.feature.machinestate.data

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

data class StateMachine(val id: String, val label: String)

data class StateFeed(val link: LinkState = LinkState(), val view: MachineView = MachineView())

interface MachineStateSource {
    val machines: Flow<List<StateMachine>>

    val feeds: Flow<Map<String, StateFeed>>

    fun commands(machineId: String): MachineCommands

    suspend fun fetchState(machineId: String): CommandResult
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteMachineStateSource(
    host: RemoteHost,
    repository: MachineRepository,
    private val fetch: JsonFetch,
    private val hostCommands: HostCommands = HostCommands(host),
) : MachineStateSource {
    override val machines: Flow<List<StateMachine>> = repository.flow
        .map { list -> list.filter { !it.revoked }.map { StateMachine(it.id, it.displayName) } }
        .distinctUntilChanged()

    override val feeds: Flow<Map<String, StateFeed>> = host.all.flatMapLatest { bundles ->
        if (bundles.isEmpty()) {
            flowOf(emptyMap())
        } else {
            combine(bundles.map { (id, bundle) -> combine(bundle.connection.states, bundle.store.view) { l, v -> id to StateFeed(l, v) } }) { it.toMap() }
        }
    }

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)

    override suspend fun fetchState(machineId: String): CommandResult = fetch.get(machineId, "machine.state")
}

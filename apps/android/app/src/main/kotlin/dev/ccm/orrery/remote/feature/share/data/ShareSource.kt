package dev.ccm.orrery.remote.feature.share.data

import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.launch

data class ShareMachine(val id: String, val label: String, val status: LinkStatus, val view: MachineView)

interface ShareSource {
    val machines: Flow<List<ShareMachine>>

    fun connect(ids: Set<String>): Set<String>

    fun restore(previous: Set<String>)

    fun focus(machineId: String)
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteShareSource(
    private val host: RemoteHost,
    private val repo: MachineRepository,
    private val scope: CoroutineScope,
) : ShareSource {
    override val machines: Flow<List<ShareMachine>> = combine(repo.flow, host.all) { list, bundles ->
        list.filter { !it.revoked }.map { it to bundles[it.id] }
    }.flatMapLatest { pairs ->
        if (pairs.isEmpty()) {
            flowOf(emptyList())
        } else {
            combine(
                pairs.map { (machine, bundle) ->
                    if (bundle == null) {
                        flowOf(ShareMachine(machine.id, machine.displayName, LinkStatus.Idle, MachineView()))
                    } else {
                        combine(bundle.connection.states, bundle.store.view) { link, view -> ShareMachine(machine.id, machine.displayName, link.status, view) }
                    }
                },
            ) { it.toList() }
        }
    }

    override fun connect(ids: Set<String>): Set<String> {
        val previous = host.live.value
        scope.launch { host.setLive(previous + ids) }
        return previous
    }

    override fun restore(previous: Set<String>) {
        scope.launch { host.setLive(previous) }
    }

    override fun focus(machineId: String) {
        scope.launch { host.setLive(host.live.value + machineId) }
    }
}

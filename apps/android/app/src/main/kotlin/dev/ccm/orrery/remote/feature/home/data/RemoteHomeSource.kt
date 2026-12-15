package dev.ccm.orrery.remote.feature.home.data

import dev.ccm.orrery.remote.feature.home.api.MachineSwitcher
import dev.ccm.orrery.remote.feature.home.api.SwitchRow
import dev.ccm.orrery.remote.feature.home.domain.MachineFacts
import dev.ccm.orrery.remote.feature.home.domain.PaneTally
import dev.ccm.orrery.remote.feature.home.domain.buildSwitchRows
import dev.ccm.orrery.remote.feature.home.domain.inboxWaitingOf
import dev.ccm.orrery.remote.feature.home.domain.osOfHello
import dev.ccm.orrery.remote.feature.home.domain.tallyOf
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.machines.LastMachineStore
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.map

private class ViewFacts(
    val os: String?,
    val updatedAt: Long?,
    val stale: Boolean,
    val hasWorkspace: Boolean,
    val tally: PaneTally,
    val inboxWaiting: Int,
)

private fun factsOf(view: MachineView): ViewFacts {
    val workspace = view.workspace
    return ViewFacts(
        os = osOfHello(view.hello),
        updatedAt = view.updatedAt,
        stale = view.stale,
        hasWorkspace = workspace != null,
        tally = tallyOf(workspace),
        inboxWaiting = inboxWaitingOf(workspace),
    )
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteHomeSource(
    private val host: RemoteHost,
    private val repository: MachineRepository,
    private val lastMachine: LastMachineStore,
) : HomeSource, MachineSwitcher {
    override val machines: StateFlow<List<Machine>> = repository.flow

    override val facts: Flow<Map<String, MachineFacts>> = host.all.flatMapLatest { bundles ->
        if (bundles.isEmpty()) {
            flowOf(emptyMap())
        } else {
            val parts = bundles.map { (id, bundle) ->
                combine(bundle.connection.states, bundle.store.view.distinctUntilChanged(::sameFacts).map(::factsOf)) { link: LinkState, v: ViewFacts ->
                    id to MachineFacts(link, v.os, v.updatedAt, v.stale, v.hasWorkspace, v.tally, v.inboxWaiting)
                }
            }
            combine(parts) { it.toMap() }
        }
    }.flowOn(Dispatchers.Default)

    private fun sameFacts(a: MachineView, b: MachineView): Boolean =
        a.workspace === b.workspace && a.hello === b.hello && a.stale == b.stale && a.updatedAt == b.updatedAt

    override suspend fun load() {
        repository.load()
    }

    override suspend fun open(id: String) {
        val machine = repository.get(id) ?: return
        lastMachine.write(id)
        if (!machine.revoked) host.setLive(setOf(id))
    }

    override suspend fun reconnect(id: String) {
        val bundle = host.find(id)
        if (bundle == null || bundle.connection.states.value.status == LinkStatus.Idle) {
            host.setLive(host.live.value + id)
        } else {
            bundle.connection.retryNow()
        }
    }

    override fun retryNow(id: String) {
        host.find(id)?.connection?.retryNow()
    }

    override suspend fun rename(id: String, name: String?) = repository.rename(id, name)

    override suspend fun forget(id: String) = host.forget(id)

    override fun rows(current: String): Flow<List<SwitchRow>> =
        combine(machines, facts) { list, f -> buildSwitchRows(list, f, current) }.distinctUntilChanged()

    override suspend fun switchTo(id: String) = open(id)
}

package dev.ccm.orrery.remote.feature.inbox.data

import dev.ccm.orrery.remote.feature.inbox.domain.MachineInbox
import dev.ccm.orrery.remote.feature.inbox.domain.parseInboxWorkspace
import dev.ccm.orrery.remote.remote.caps.QUEUE_CAP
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

data class InboxFeed(val machineName: String, val link: LinkState, val view: MachineView)

interface InboxSource {
    fun machine(machineId: String): Flow<InboxFeed>

    fun all(): Flow<List<MachineInbox>>

    fun commands(machineId: String): MachineCommands

    suspend fun enterAll(): Set<String>

    suspend fun leave(added: Set<String>)
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteInboxSource(private val host: RemoteHost, private val machines: MachineRepository) : InboxSource {
    private val hostCommands = HostCommands(host)

    private fun view(id: String): Flow<MachineView> = host.all.flatMapLatest { it[id]?.store?.view ?: flowOf(MachineView()) }

    private fun link(id: String): Flow<LinkState> = host.all.flatMapLatest { it[id]?.connection?.states ?: flowOf(LinkState()) }

    override fun machine(machineId: String): Flow<InboxFeed> {
        val name = machines.flow.map { list -> list.firstOrNull { it.id == machineId }?.displayName.orEmpty() }.distinctUntilChanged()
        return combine(name, link(machineId), view(machineId)) { n, l, v -> InboxFeed(n, l, v) }
    }

    override fun all(): Flow<List<MachineInbox>> = machines.flow.flatMapLatest { list ->
        val usable = list.filter { !it.revoked }
        if (usable.isEmpty()) {
            flowOf(emptyList())
        } else {
            combine(usable.map { m -> view(m.id).map { v -> inboxOf(m.id, m.displayName, v) } }) { it.toList() }
        }
    }

    private fun inboxOf(id: String, name: String, v: MachineView) = MachineInbox(
        id = id,
        name = name,
        workspace = parseInboxWorkspace(v.workspace),
        live = !v.stale && !v.fromCache,
        canChat = v.role.canChat,
        chatEnabled = v.chatEnabled,
        canSnooze = v.role.canChat && v.hasCap(QUEUE_CAP),
    )

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)

    override suspend fun enterAll(): Set<String> {
        machines.load()
        val ids = machines.all.filter { !it.revoked }.map { it.id }.toSet()
        val before = host.live.value
        host.setLive(before + ids)
        return ids - before
    }

    override suspend fun leave(added: Set<String>) {
        if (added.isEmpty()) return
        host.setLive(host.live.value - added)
    }
}

class SwitchCommands(private val source: InboxSource) : MachineCommands {
    @Volatile
    var machineId: String = ""

    override val link: LinkState
        get() = source.commands(machineId).link

    override suspend fun run(type: String, fields: kotlinx.serialization.json.JsonObject?, timeoutMillis: Long?) =
        source.commands(machineId).run(type, fields, timeoutMillis)
}

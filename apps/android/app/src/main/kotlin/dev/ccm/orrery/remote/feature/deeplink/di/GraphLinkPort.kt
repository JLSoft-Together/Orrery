package dev.ccm.orrery.remote.feature.deeplink.di

import dev.ccm.orrery.remote.feature.deeplink.api.LinkFeed
import dev.ccm.orrery.remote.feature.deeplink.api.LinkPort
import dev.ccm.orrery.remote.feature.home.api.MachineSwitcher
import dev.ccm.orrery.remote.feature.push.api.PushEntry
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

@OptIn(ExperimentalCoroutinesApi::class)
class GraphLinkPort(
    private val host: RemoteHost,
    private val machines: MachineRepository,
    private val switcher: MachineSwitcher,
    private val push: () -> PushEntry,
) : LinkPort {
    private val hostCommands = HostCommands(host)

    override fun known(machineId: String): Boolean = machines.all.any { it.id == machineId && !it.revoked }

    override suspend fun select(machineId: String) = switcher.switchTo(machineId)

    override fun feed(machineId: String): Flow<LinkFeed> {
        val name = machines.flow.map { list -> list.firstOrNull { it.id == machineId }?.displayName.orEmpty() }.distinctUntilChanged()
        val link = host.all.flatMapLatest { it[machineId]?.connection?.states ?: flowOf(LinkState()) }
        val view = host.all.flatMapLatest { it[machineId]?.store?.view ?: flowOf(MachineView()) }
        return combine(name, link, view) { n, l, v -> LinkFeed(n, l, v) }
    }

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)

    override fun stopped(machineId: String, paneKey: String) = push().showStopped(machineId, paneKey)
}

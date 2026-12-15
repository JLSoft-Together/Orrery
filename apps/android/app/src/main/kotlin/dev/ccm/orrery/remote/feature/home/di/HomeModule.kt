package dev.ccm.orrery.remote.feature.home.di

import dev.ccm.orrery.remote.feature.home.api.MachineSwitcher
import dev.ccm.orrery.remote.feature.home.data.HomeSource
import dev.ccm.orrery.remote.feature.home.data.RemoteHomeSource
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.LastMachineStore
import dev.ccm.orrery.remote.remote.machines.MachineRepository

class HomeModule(host: RemoteHost, machines: MachineRepository, lastMachine: LastMachineStore) {
    private val remote = RemoteHomeSource(host, machines, lastMachine)
    val source: HomeSource = remote
    val switcher: MachineSwitcher = remote
}

package dev.ccm.orrery.remote.feature.machinestate.di

import dev.ccm.orrery.remote.feature.machinestate.data.MachineStateSource
import dev.ccm.orrery.remote.feature.machinestate.data.RemoteMachineStateSource
import dev.ccm.orrery.remote.remote.command.JsonFetch
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository

class MachineStateModule(host: RemoteHost, machines: MachineRepository, fetch: JsonFetch) {
    val source: MachineStateSource = RemoteMachineStateSource(host, machines, fetch)
}

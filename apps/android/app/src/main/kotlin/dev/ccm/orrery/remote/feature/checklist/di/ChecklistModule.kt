package dev.ccm.orrery.remote.feature.checklist.di

import dev.ccm.orrery.remote.feature.checklist.data.ChecklistSource
import dev.ccm.orrery.remote.feature.checklist.data.RemoteChecklistSource
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository

class ChecklistModule(host: RemoteHost, machines: MachineRepository) {
    val source: ChecklistSource = RemoteChecklistSource(host, machines)
}

package dev.ccm.orrery.remote.feature.needsyou.data

import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.HostCommands
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.link.LinkState
import kotlinx.serialization.json.JsonObject

interface NeedsSource {
    fun commands(machineId: String): MachineCommands
}

class HostNeedsSource(host: RemoteHost) : NeedsSource {
    private val hostCommands = HostCommands(host)

    override fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)
}

class SwitchCommands(private val source: NeedsSource) : MachineCommands {
    @Volatile
    var machineId: String = ""

    override val link: LinkState
        get() = source.commands(machineId).link

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult =
        source.commands(machineId).run(type, fields, timeoutMillis)
}

package dev.ccm.orrery.remote.remote.command

import dev.ccm.orrery.remote.remote.host.RemoteHost
import kotlinx.serialization.json.JsonObject

fun interface JsonFetch {
    suspend fun get(machineId: String, type: String): CommandResult
}

class RemoteFetch(
    private val host: RemoteHost,
    private val commands: HostCommands = HostCommands(host),
) : JsonFetch {
    override suspend fun get(machineId: String, type: String): CommandResult {
        val machine = commands.of(machineId)
        if (machine.link.isReady) return machine.run(type)
        var got: CommandResult? = null
        host.peek(machineId) { got = machine.run(type) }
        got?.let { return it }
        if (machine.link.isReady) return machine.run(type)
        return CommandResult.Failed(CommandError("offline", null, connFailure(machine.link, "offline")))
    }
}

fun JsonObject.replyData(): JsonObject = (get("data") as? JsonObject) ?: this

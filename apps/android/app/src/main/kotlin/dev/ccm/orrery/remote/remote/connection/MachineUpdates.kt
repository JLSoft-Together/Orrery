package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.machines.RelayToken
import dev.ccm.orrery.remote.remote.session.stringOf
import kotlinx.serialization.json.JsonObject

object MachineUpdates {
    fun routeUpdate(machine: Machine, opened: Opened, reply: JsonObject): Machine? {
        var updated = machine
        var changed = false
        val endpoint = opened.endpoint
        if (endpoint != null && (machine.lastHost != endpoint.host || machine.lastPort != endpoint.port)) {
            updated = updated.copy(lastHost = endpoint.host, lastPort = endpoint.port)
            changed = true
        }
        reply.stringOf("relayToken")?.let { RelayToken.parse(it) }?.let {
            updated = updated.copy(relayToken = it)
            changed = true
        }
        val name = reply.stringOf("name")
        if (!name.isNullOrEmpty() && name != machine.name) {
            updated = updated.copy(name = name)
            changed = true
        }
        return if (changed) updated else null
    }

    suspend fun rememberRoute(machines: MachineRepository, machine: Machine, opened: Opened, reply: JsonObject) {
        routeUpdate(machine, opened, reply)?.let { machines.save(it) }
    }

    suspend fun storeRelayToken(machines: MachineRepository, machineId: String, token: String) {
        val parsed = RelayToken.parse(token) ?: return
        val machine = machines.get(machineId) ?: return
        machines.save(machine.copy(relayToken = parsed))
    }

    suspend fun markRevoked(machines: MachineRepository, machineId: String) {
        val machine = machines.get(machineId) ?: return
        machines.save(machine.copy(revoked = true))
    }
}

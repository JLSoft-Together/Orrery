package dev.ccm.orrery.remote.remote.store

import dev.ccm.orrery.remote.remote.machines.Machine

fun liveMachineIds(machines: List<Machine>, active: String?, open: Set<String>): Set<String> {
    val wanted = buildSet {
        if (active != null) add(active)
        addAll(open)
    }
    return machines.asSequence().filter { !it.revoked && it.id in wanted }.map { it.id }.toCollection(LinkedHashSet())
}

data class LiveDiff(val connect: Set<String>, val disconnect: Set<String>) {
    val isEmpty: Boolean
        get() = connect.isEmpty() && disconnect.isEmpty()
}

fun diffLive(current: Set<String>, next: Set<String>): LiveDiff =
    LiveDiff(connect = next - current, disconnect = current - next)

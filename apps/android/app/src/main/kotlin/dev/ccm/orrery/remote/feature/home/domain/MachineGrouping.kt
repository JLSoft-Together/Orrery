package dev.ccm.orrery.remote.feature.home.domain

import dev.ccm.orrery.remote.remote.machines.Machine
import java.util.Base64

data class MachineGroups(val primary: List<Machine>, val duplicates: List<Machine>)

fun machineKeyOf(machine: Machine): String = Base64.getUrlEncoder().encodeToString(machine.mkey)

private fun Machine.hasBlankKey(): Boolean = mkey.all { it.toInt() == 0 }

fun groupMachines(machines: List<Machine>, readyIds: Set<String>): MachineGroups {
    val parent = IntArray(machines.size) { it }
    fun find(start: Int): Int {
        var i = start
        while (parent[i] != i) {
            parent[i] = parent[parent[i]]
            i = parent[i]
        }
        return i
    }
    fun union(a: Int, b: Int) {
        val ra = find(a)
        val rb = find(b)
        if (ra != rb) parent[rb] = ra
    }

    val byId = HashMap<String, Int>()
    val byKey = HashMap<String, Int>()
    machines.forEachIndexed { i, m ->
        byId[m.id]?.let { union(it, i) }
        byId[m.id] = i
        if (m.hasBlankKey()) return@forEachIndexed
        val key = machineKeyOf(m)
        byKey[key]?.let { union(it, i) }
        byKey[key] = i
    }
    val groups = LinkedHashMap<Int, MutableList<Int>>()
    machines.indices.forEach { groups.getOrPut(find(it)) { mutableListOf() }.add(it) }
    val order = compareByDescending<Int> { machines[it].id in readyIds }
        .thenBy { machines[it].revoked }
        .thenByDescending { machines[it].pairedAt }
    val keep = groups.values.map { group -> group.sortedWith(order).first() }.toSet()
    val primary = machines.filterIndexed { i, _ -> i in keep }
    val duplicates = machines.filterIndexed { i, _ -> i !in keep }.sortedByDescending { it.pairedAt }
    return MachineGroups(primary, duplicates)
}

fun switchableMachines(machines: List<Machine>, readyIds: Set<String>): List<Machine> =
    groupMachines(machines, readyIds).primary.filter { !it.revoked }

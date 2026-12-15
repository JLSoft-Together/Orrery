package dev.ccm.orrery.remote.feature.home.domain

import dev.ccm.orrery.remote.feature.home.api.SwitchRow
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.machines.Machine

fun othersWaiting(rows: List<SwitchRow>): Int = rows.filter { !it.current }.sumOf { it.waiting }

fun nextMachineId(ids: List<String>, current: String, step: Int): String? {
    val at = ids.indexOf(current)
    if (at < 0 || step == 0) return null
    val next = at + step
    if (next < 0 || next >= ids.size) return null
    return ids[next]
}

fun buildSwitchRows(
    machines: List<Machine>,
    facts: Map<String, MachineFacts>,
    current: String,
): List<SwitchRow> {
    val ready = machines.filter { facts[it.id]?.link?.status == LinkStatus.Ready }.map { it.id }.toSet()
    val labels = machineLabels(machines) { facts[it]?.os }
    return switchableMachines(machines, ready).map { m ->
        val f = facts[m.id] ?: MachineFacts()
        SwitchRow(m.id, labels[m.id] ?: m.displayName, f.link, f.tally.needs, m.id == current)
    }
}

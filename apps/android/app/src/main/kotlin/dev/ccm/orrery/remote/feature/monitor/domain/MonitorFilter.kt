package dev.ccm.orrery.remote.feature.monitor.domain

import dev.ccm.orrery.remote.core.kit.RailState

enum class MonitorFilter { All, Running, Waiting, Idle }

fun isRunning(rail: RailState): Boolean = rail == RailState.Working || rail == RailState.Subagents

fun isWaiting(rail: RailState): Boolean = rail == RailState.Asked || rail == RailState.Failed

fun matchesFilter(filter: MonitorFilter, session: MonitorSession): Boolean = when (filter) {
    MonitorFilter.All -> true
    MonitorFilter.Running -> isRunning(session.rail)
    MonitorFilter.Waiting -> isWaiting(session.rail)
    MonitorFilter.Idle -> !isRunning(session.rail) && !isWaiting(session.rail)
}

private fun rank(rail: RailState): Int = when {
    isWaiting(rail) -> 0
    isRunning(rail) -> 1
    else -> 2
}

fun flattenSessions(projects: List<MonitorProject>): List<MonitorSession> =
    projects.flatMap { it.sessions }.sortedBy { rank(it.rail) }

data class StateGroup(val state: RailState, val sessions: List<MonitorSession>)

private val GROUP_ORDER = listOf(RailState.Failed, RailState.Asked, RailState.Working, RailState.Done, RailState.Idle)

private fun bucket(rail: RailState): RailState = when (rail) {
    RailState.Subagents -> RailState.Working
    RailState.Starting, RailState.Ended, RailState.Parked -> RailState.Idle
    else -> rail
}

fun groupByState(sessions: List<MonitorSession>): List<StateGroup> =
    GROUP_ORDER.mapNotNull { state ->
        val mine = sessions.filter { bucket(it.rail) == state }
        if (mine.isEmpty()) null else StateGroup(state, mine)
    }

fun filterCounts(sessions: List<MonitorSession>): Map<MonitorFilter, Int> =
    MonitorFilter.entries.associateWith { f -> sessions.count { matchesFilter(f, it) } }

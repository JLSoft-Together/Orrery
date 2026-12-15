package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorFilter
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSession
import dev.ccm.orrery.remote.feature.monitor.domain.filterCounts
import dev.ccm.orrery.remote.feature.monitor.domain.flattenSessions
import dev.ccm.orrery.remote.feature.monitor.domain.groupByState
import dev.ccm.orrery.remote.feature.monitor.domain.matchesFilter
import dev.ccm.orrery.remote.feature.monitor.domain.parseMonitor
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class MonitorFilterTest {
    private fun session(id: String, rail: RailState) = MonitorSession(terminalId = id, title = id, rail = rail, subagents = emptyList())

    @Test
    fun filtersMatchRailGroups() {
        val working = session("w", RailState.Working)
        val sub = session("s", RailState.Subagents)
        val asked = session("a", RailState.Asked)
        val failed = session("f", RailState.Failed)
        val done = session("d", RailState.Done)
        val idle = session("i", RailState.Idle)
        assertTrue(listOf(working, sub, asked, failed, done, idle).all { matchesFilter(MonitorFilter.All, it) })
        assertTrue(matchesFilter(MonitorFilter.Running, working) && matchesFilter(MonitorFilter.Running, sub))
        assertFalse(matchesFilter(MonitorFilter.Running, asked))
        assertTrue(matchesFilter(MonitorFilter.Waiting, asked) && matchesFilter(MonitorFilter.Waiting, failed))
        assertTrue(matchesFilter(MonitorFilter.Idle, done) && matchesFilter(MonitorFilter.Idle, idle))
        assertFalse(matchesFilter(MonitorFilter.Idle, working))
    }

    @Test
    fun flattenSortsWaitingThenRunningThenRestKeepingOrder() {
        val projects = parseMonitor(scenarioSnapshot())
        assertEquals(listOf("t-b", "t-a", "t-c", "t-d", "t-e"), flattenSessions(projects).map { it.terminalId })
    }

    @Test
    fun countsPerFilter() {
        val counts = filterCounts(flattenSessions(parseMonitor(scenarioSnapshot())))
        assertEquals(5, counts[MonitorFilter.All])
        assertEquals(2, counts[MonitorFilter.Running])
        assertEquals(1, counts[MonitorFilter.Waiting])
        assertEquals(2, counts[MonitorFilter.Idle])
    }

    @Test
    fun groupByStateBucketsAndOrders() {
        val groups = groupByState(
            listOf(
                session("a", RailState.Idle),
                session("b", RailState.Subagents),
                session("c", RailState.Failed),
                session("d", RailState.Parked),
                session("e", RailState.Done),
                session("f", RailState.Working),
            ),
        )
        assertEquals(listOf(RailState.Failed, RailState.Working, RailState.Done, RailState.Idle), groups.map { it.state })
        assertEquals(listOf("b", "f"), groups[1].sessions.map { it.terminalId })
        assertEquals(listOf("a", "d"), groups[3].sessions.map { it.terminalId })
    }
}

package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.feature.monitor.domain.baseName
import dev.ccm.orrery.remote.feature.monitor.domain.parseMonitor
import dev.ccm.orrery.remote.feature.monitor.domain.railOfStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MonitorModelTest {
    @Test
    fun nullOrEmptySnapshotGivesNoProjects() {
        assertTrue(parseMonitor(null).isEmpty())
        assertTrue(parseMonitor(json("""{"terminals":[]}""")).isEmpty())
    }

    @Test
    fun groupsByCwdCaseAndSlashInsensitiveAndNamesByBase() {
        val projects = parseMonitor(
            json(
                """{"terminals":[
                {"id":"1","cwd":"C:\\Work\\App","status":"idle"},
                {"id":"2","cwd":"c:/work/app","status":"idle"},
                {"id":"3","status":"idle"}
            ]}""",
            ),
        )
        assertEquals(2, projects.size)
        val app = projects.first { it.name == "app" }
        assertEquals(listOf("1", "2"), app.sessions.map { it.terminalId })
        assertEquals("", projects.first { it.cwd == null }.name)
    }

    @Test
    fun sessionsAndProjectsSortByUrgency() {
        val projects = parseMonitor(scenarioSnapshot())
        assertEquals(listOf("claude-code-monitor", "ads"), projects.map { it.name })
        assertEquals(listOf("t-b", "t-a", "t-d", "t-e"), projects[0].sessions.map { it.terminalId })
        assertEquals(RailState.Asked, projects[0].sessions[0].rail)
    }

    @Test
    fun sessionFieldsComeFromTerminalAndMainAgent() {
        val s = parseMonitor(scenarioSnapshot()).flatMap { it.sessions }.first { it.terminalId == "t-a" }
        assertEquals("Opus 4.7", s.model)
        assertEquals("Edit", s.tool)
        assertEquals("docs/design/index.html", s.toolSummary)
        assertEquals(54, s.contextPct)
        assertEquals(182000, s.totalTokens)
        assertEquals("feat/v97-mobile", s.branch)
        assertEquals("claude", s.provider)
        assertNotNull(s.statusSinceMillis)
        assertNull(s.alias)
    }

    @Test
    fun aliasWinsOverTitle() {
        val s = parseMonitor(json("""{"terminals":[{"id":"x","title":"t","alias":"mine"}]}""")).single().sessions.single()
        assertEquals("mine", s.title)
        assertEquals("mine", s.alias)
    }

    @Test
    fun missingTitleFallsBackToId() {
        val s = parseMonitor(json("""{"terminals":[{"id":"x"}]}""")).single().sessions.single()
        assertEquals("x", s.title)
    }

    @Test
    fun subagentsAreOrderedAsTreeWithDepth() {
        val s = parseMonitor(
            json(
                """{"terminals":[{"id":"t"}],"agents":[
                {"id":"m","terminalId":"t","role":"main"},
                {"id":"s2","terminalId":"t","role":"subagent","parentId":"s1","description":"child"},
                {"id":"s1","terminalId":"t","role":"subagent","parentId":"m","name":"first"},
                {"id":"s3","terminalId":"t","role":"subagent","parentId":"ghost","type":"orphan"},
                {"id":"s4","terminalId":"t","role":"subagent","type":"rootless"}
            ]}""",
            ),
        ).single().sessions.single()
        assertEquals(listOf("s1", "s2", "s3", "s4"), s.subagents.map { it.id })
        assertEquals(listOf(1, 2, 1, 1), s.subagents.map { it.depth })
        assertEquals(listOf("first", "child", "orphan", "rootless"), s.subagents.map { it.name })
    }

    @Test
    fun subagentsWithoutMainAreListedOnce() {
        val s = parseMonitor(
            json("""{"terminals":[{"id":"t"}],"agents":[{"id":"s1","terminalId":"t","role":"subagent","name":"a"}]}"""),
        ).single().sessions.single()
        assertEquals(listOf("s1"), s.subagents.map { it.id })
    }

    @Test
    fun cyclicParentsDoNotLoopForever() {
        val s = parseMonitor(
            json(
                """{"terminals":[{"id":"t"}],"agents":[
                {"id":"m","terminalId":"t","role":"main"},
                {"id":"a","terminalId":"t","role":"subagent","parentId":"m"},
                {"id":"b","terminalId":"t","role":"subagent","parentId":"a"},
                {"id":"c","terminalId":"t","role":"subagent","parentId":"c"}
            ]}""",
            ),
        ).single().sessions.single()
        assertEquals(listOf("a", "b"), s.subagents.map { it.id })
    }

    @Test
    fun contextPercentIsRoundedAndClamped() {
        val s = parseMonitor(
            json("""{"terminals":[{"id":"t"}],"agents":[{"id":"m","terminalId":"t","role":"main","contextPct":134.6,"totalTokens":12.9}]}"""),
        ).single().sessions.single()
        assertEquals(100, s.contextPct)
        assertEquals(12, s.totalTokens)
        val low = parseMonitor(
            json("""{"terminals":[{"id":"t"}],"agents":[{"id":"m","terminalId":"t","role":"main","contextPct":-4}]}"""),
        ).single().sessions.single()
        assertEquals(0, low.contextPct)
    }

    @Test
    fun badStatusSinceBecomesNull() {
        val s = parseMonitor(json("""{"terminals":[{"id":"t","statusSince":"yesterday"}]}""")).single().sessions.single()
        assertNull(s.statusSinceMillis)
    }

    @Test
    fun terminalsWithoutIdAreSkipped() {
        assertTrue(parseMonitor(json("""{"terminals":[{"title":"x"},"junk",{"id":""}]}""")).isEmpty())
    }

    @Test
    fun statusMapping() {
        assertEquals(RailState.Working, railOfStatus("working"))
        assertEquals(RailState.Asked, railOfStatus("waiting"))
        assertEquals(RailState.Failed, railOfStatus("error"))
        assertEquals(RailState.Failed, railOfStatus("failed"))
        assertEquals(RailState.Done, railOfStatus("completed"))
        assertEquals(RailState.Done, railOfStatus("done"))
        assertEquals(RailState.Idle, railOfStatus("whatever"))
        assertEquals(RailState.Idle, railOfStatus(null))
    }

    @Test
    fun baseNameHandlesBothSeparators() {
        assertEquals("app", baseName("C:\\work\\app\\"))
        assertEquals("app", baseName("/home/me/app"))
        assertEquals("/", baseName("/"))
    }
}

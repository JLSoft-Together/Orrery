package dev.ccm.orrery.remote.feature.machinestate.domain

import dev.ccm.orrery.remote.feature.pipeline.jsonOf
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MachineStateModelTest {
    @Test
    fun parsesAFullReply() {
        val state = machineStateFromReply(
            jsonOf(
                """{"ok":true,"data":{"at":1765800000,"panes":5,"projects":[{"name":"Orrery","branch":"master","ahead":2,"behind":0,
                "handoff":{"name":"HANDOFF-2026-12-15-1000.md","at":1765800000000},"pipeline":3,"agents":["p1","p2"]}]}}""",
            ),
        )!!
        assertEquals(5, state.panes)
        val project = state.projects.single()
        assertEquals("master", project.branch)
        assertEquals(2L, project.ahead)
        assertEquals(0L, project.behind)
        assertEquals(3, project.pipeline)
        assertEquals(listOf("p1", "p2"), project.agents)
        assertTrue(project.canHandoff)
        assertTrue(project.hasSync)
    }

    @Test
    fun badFieldsAreDroppedNotThrown() {
        val name = "A".repeat(200)
        val state = parseMachineState(
            jsonOf(
                """{"panes":"x","projects":["nope",{"name":""},
                {"name":"$name","branch":5,"ahead":"many","behind":-3,"handoff":{"name":"../etc/passwd","at":1},"pipeline":"x",
                 "agents":["ok",7,"bad key!","ok",""]}]}""",
            ),
        )!!
        assertEquals(0, state.panes)
        val project = state.projects.single()
        assertEquals(80, project.name.length)
        assertNull(project.branch)
        assertNull(project.ahead)
        assertNull(project.behind)
        assertFalse(project.hasSync)
        assertNull(project.handoff)
        assertEquals(0, project.pipeline)
        assertEquals(listOf("ok"), project.agents)
        assertFalse(project.canHandoff)
    }

    @Test
    fun maxSixProjectsAndNonMapIsNull() {
        val projects = (0 until 9).joinToString(",") { """{"name":"p$it"}""" }
        assertEquals(6, parseMachineState(jsonOf("""{"projects":[$projects]}"""))!!.projects.size)
        assertNull(parseMachineState(null))
        assertNull(parseMachineState(kotlinx.serialization.json.JsonPrimitive("x")))
    }

    @Test
    fun latestHandoffPicksTheNewest() {
        val state = parseMachineState(
            jsonOf(
                """{"projects":[{"name":"a","handoff":{"name":"HANDOFF-a.md","at":100}},
                {"name":"b","handoff":{"name":"HANDOFF-b.md","at":300}},{"name":"c","handoff":{"name":"HANDOFF-c.md","at":200}}]}""",
            ),
        )!!
        assertEquals("HANDOFF-b.md", state.latestHandoff!!.name)
    }

    @Test
    fun roleMissingMeansFull() {
        assertTrue(canHandoffRole(null))
        assertTrue(canHandoffRole(jsonOf("""{"role":"full"}""")))
        assertFalse(canHandoffRole(jsonOf("""{"role":"chat"}""")))
        assertFalse(canHandoffRole(jsonOf("""{"role":"view"}""")))
    }

    @Test
    fun targetsFallBackToThePaneKey() {
        val targets = handoffTargets(listOf("a", "b"), mapOf("a" to "Claude 1"))
        assertEquals(listOf("Claude 1", "b"), targets.map { it.title })
    }

    @Test
    fun paneTitlesAndPayload() {
        val titles = paneTitles(jsonOf("""{"tabs":[{"panes":[{"key":"p1","title":"Claude 1"},{"key":"p2"}]}]}"""))
        assertEquals(mapOf("p1" to "Claude 1", "p2" to ""), titles)
        assertEquals("""{"paneKey":"p1","name":"HANDOFF-x.md"}""", handoffFields("p1", "HANDOFF-x.md").toString())
    }

    @Test
    fun elapsedUnits() {
        assertEquals(StateElapsedUnit.LessThanMinute, stateElapsed(59_000).unit)
        assertEquals(StateElapsed(StateElapsedUnit.Minutes, 5), stateElapsed(300_000))
        assertEquals(StateElapsed(StateElapsedUnit.Hours, 2), stateElapsed(7_200_000))
        assertEquals(StateElapsed(StateElapsedUnit.Days, 3), stateElapsed(3 * 86_400_000L))
        assertEquals(StateElapsedUnit.LessThanMinute, stateElapsed(-5).unit)
    }
}

package dev.ccm.orrery.remote.feature.pipeline.domain

import dev.ccm.orrery.remote.feature.pipeline.SAMPLE_WORKSPACE
import dev.ccm.orrery.remote.feature.pipeline.jsonOf
import dev.ccm.orrery.remote.feature.pipeline.sampleReply
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PipelineModelTest {
    private fun sampleData(): PipelineData = pipelineFromReply(sampleReply())!!

    @Test
    fun cardsLandInColumnsWithWaitingReasonsFirst() {
        val data = sampleData()
        val cards = data.cards
        assertEquals(
            listOf(
                "w2" to PipelineColumn.Waiting,
                "WP-3" to PipelineColumn.Waiting,
                "w3" to PipelineColumn.Todo,
                "WP-5" to PipelineColumn.Todo,
                "w1" to PipelineColumn.Done,
                "WP-7" to PipelineColumn.Done,
            ),
            cards.map { it.label to it.column },
        )
        assertEquals(ReasonKind.Gate, cards[0].reason)
        assertEquals("G2: approve", cards[0].reasonNote)
        assertEquals("p1", cards[0].pane)
        assertEquals(ReasonKind.Partial, cards[1].reason)
        assertEquals(1, data.done)
        assertEquals(3, data.total)
    }

    @Test
    fun onlyAnUnmergedPackageWithChangesOffersMergeThroughAPane() {
        val cards = sampleData().cards
        val wp3 = cards.first { it.label == "WP-3" }
        val wp7 = cards.first { it.label == "WP-7" }
        assertTrue(wp3.canMerge)
        assertEquals("3", wp3.mergeN)
        assertEquals("p1", wp3.mergePane)
        assertFalse(wp7.canMerge)
    }

    @Test
    fun failedPhasesAndStoppedPipelinesWaitBadInputIsDropped() {
        val data = parsePipelineData(
            jsonOf(
                """{"projects":[
                {"name":"web","pipelines":[
                  {"id":"one","status":"stopped","phases":[{"id":"a","status":"running"},{"id":"b","status":"todo"},{"id":"","status":"done"}]},
                  {"id":"two","phases":[{"id":"f","status":"failed","note":"tests red"}]},
                  {"phases":[]}],
                 "wps":[{"n":"../x"},{"n":"1","pane":"bad key"}]},
                {"name":"","pipelines":[]},"junk"]}""",
            ),
        )!!
        assertEquals(1, data.projects.size)
        assertEquals(2, data.projects.single().pipelines.size)
        val cards = data.cards
        assertEquals(ReasonKind.Failed, cards.first().reason)
        assertEquals("tests red", cards.first().reasonNote)
        assertEquals("a", cards.single { it.reason == ReasonKind.Stopped }.label)
        assertNull(cards.first { it.label == "WP-1" }.pane)
        assertNull(parsePipelineData(null))
    }

    @Test
    fun agentWaitingAndRunningPackages() {
        val data = parsePipelineData(
            jsonOf(
                """{"projects":[{"name":"p","pane":"q","wps":[
                {"n":"1","pane":"a","waiting":true},{"n":"2","pane":"b"},{"n":"3","report":"BLOCKED"},{"n":"1"}]}]}""",
            ),
        )!!
        val cards = data.cards.associateBy { it.label }
        assertEquals(ReasonKind.Agent, cards.getValue("WP-1").reason)
        assertEquals(PipelineColumn.Running, cards.getValue("WP-2").column)
        assertEquals(ReasonKind.Blocked, cards.getValue("WP-3").reason)
        assertTrue(cards.getValue("WP-3").isProblem)
        assertEquals(3, data.cards.size)
    }

    @Test
    fun failedSortsBeforeGate() {
        val data = parsePipelineData(
            jsonOf(
                """{"projects":[{"name":"p","pane":"q","pipelines":[
                {"id":"g","status":"waiting","waiting":{"gate":"G1"},"phases":[{"id":"x","status":"todo"}]},
                {"id":"f","phases":[{"id":"y","status":"failed"}]}]}]}""",
            ),
        )!!
        assertEquals(listOf(ReasonKind.Failed, ReasonKind.Gate), data.cards.map { it.reason })
        assertEquals("", data.cards.first().reasonNote)
    }

    @Test
    fun limitsAreEnforced() {
        val projects = (0 until 9).joinToString(",") { """{"name":"p$it","wps":[{"n":"1"}]}""" }
        assertEquals(PIPELINE_MAX_PROJECTS, parsePipelineData(jsonOf("""{"projects":[$projects]}"""))!!.projects.size)
        val phases = (0 until 80).joinToString(",") { """{"id":"x$it"}""" }
        val project = parsePipelineData(jsonOf("""{"projects":[{"name":"p","pipelines":[{"id":"a","phases":[$phases]}]}]}"""))!!
        assertEquals(PIPELINE_MAX_PHASES, project.projects.single().pipelines.single().phases.size)
    }

    @Test
    fun findPaneReadsWorkspace() {
        val agent = findPane(SAMPLE_WORKSPACE, "p1")
        assertNotNull(agent)
        assertTrue(agent!!.isAgent)
        assertEquals("s1", agent.sessionId)
        assertFalse(findPane(SAMPLE_WORKSPACE, "p2")!!.isAgent)
        assertNull(findPane(SAMPLE_WORKSPACE, "zz"))
        assertNull(findPane(null, "p1"))
    }

    @Test
    fun mergeFieldsMatchFlutterPayload() {
        assertEquals("""{"paneKey":"p1","n":"3"}""", mergeFields("p1", "3").toString())
    }
}

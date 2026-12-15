package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.feature.monitor.domain.TIMELINE_MAX_BARS
import dev.ccm.orrery.remote.feature.monitor.domain.parseSubTimeline
import java.time.Instant
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SubagentTimelineTest {
    private val t0 = "2026-12-15T10:00:00.000Z"
    private val base = Instant.parse(t0).toEpochMilli()

    @Test
    fun keepsNameStatusAndTimesOnly() {
        val tl = parseSubTimeline(
            json(
                """{"agents":[
                {"id":"m","terminalId":"t1","role":"main","status":"working"},
                {"id":"s1","terminalId":"t1","role":"subagent","parentId":"m","type":"Explore","description":"secret prompt text","status":"completed","startedAt":"$t0","completedAt":"2026-12-15T10:00:30.000Z"},
                {"id":"s2","terminalId":"t1","role":"subagent","parentId":"s1","name":"child","status":"working","startedAt":"2026-12-15T10:00:10.000Z"},
                {"id":"x","terminalId":"t2","role":"subagent","startedAt":"$t0","status":"working"}
            ]}""",
            ),
            "t1",
            base + 60_000,
        )!!
        assertEquals(listOf("Explore", "child"), tl.bars.map { it.label })
        assertEquals(RailState.Done, tl.bars[0].rail)
        assertEquals(30_000L, tl.bars[0].lengthMs)
        assertTrue(tl.bars[1].running)
        assertEquals(1, tl.bars[1].depth)
        assertEquals(RailState.Working, tl.bars[1].rail)
        assertEquals(1, tl.running)
        assertEquals(base, tl.fromMs)
        assertEquals(base + 60_000, tl.toMs)
        assertFalse(tl.bars[0].toString().contains("secret"))
    }

    @Test
    fun nullInputsAndEmptyAgents() {
        assertNull(parseSubTimeline(null, "t1", base))
        assertNull(parseSubTimeline(json("""{"agents":[]}"""), null, base))
        val empty = parseSubTimeline(json("""{"agents":[]}"""), "t1", base)!!
        assertTrue(empty.bars.isEmpty())
        assertEquals(base, empty.fromMs)
    }

    @Test
    fun shortBarsGetMinimumLengthAndFractionsStayInRange() {
        val tl = parseSubTimeline(
            json("""{"agents":[{"id":"s","terminalId":"t","role":"subagent","status":"done","startedAt":"$t0","completedAt":"$t0"}]}"""),
            "t",
            base,
        )!!
        assertEquals(1000L, tl.bars.single().lengthMs)
        assertEquals(0f, tl.startFraction(tl.bars.single()), 0.0001f)
        assertEquals(1f, tl.widthFraction(tl.bars.single()), 0.0001f)
    }

    @Test
    fun onlyLastSixtyBarsAreKept() {
        val agents = (0 until 75).joinToString(",") { i ->
            val start = Instant.ofEpochMilli(base + i * 1000L)
            """{"id":"s$i","terminalId":"t","role":"subagent","status":"done","startedAt":"$start","completedAt":"${start.plusSeconds(5)}"}"""
        }
        val tl = parseSubTimeline(json("""{"agents":[$agents]}"""), "t", base + 200_000)!!
        assertEquals(TIMELINE_MAX_BARS, tl.bars.size)
        assertEquals("s15", tl.bars.first().id)
        assertEquals("s74", tl.bars.last().id)
    }

    @Test
    fun agentsWithoutStartOrIdAreSkippedAndLabelsAreCleaned() {
        val tl = parseSubTimeline(
            json(
                """{"agents":[
                {"id":"a","terminalId":"t","role":"subagent","status":"done"},
                {"terminalId":"t","role":"subagent","startedAt":"$t0"},
                {"id":"c","terminalId":"t","role":"subagent","status":"done","startedAt":"$t0","name":"  hi\u0007there ${"x".repeat(60)}"}
            ]}""",
            ),
            "t",
            base,
        )!!
        assertEquals(1, tl.bars.size)
        assertEquals(40, tl.bars.single().label.length)
        assertTrue(tl.bars.single().label.startsWith("hithere"))
    }

    @Test
    fun runningWithoutCompletionEndsAtNow() {
        val tl = parseSubTimeline(
            json("""{"agents":[{"id":"s","terminalId":"t","role":"subagent","status":"waiting","startedAt":"$t0"}]}"""),
            "t",
            base + 5000,
        )!!
        assertEquals(base + 5000, tl.bars.single().endMs)
        assertTrue(tl.bars.single().running)
    }
}

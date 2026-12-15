package dev.ccm.orrery.remote.feature.viewers.domain

import dev.ccm.orrery.remote.feature.viewers.ROOT
import dev.ccm.orrery.remote.feature.viewers.domain.run.RUN_LINES_MAX
import dev.ccm.orrery.remote.feature.viewers.domain.run.RUN_LOG_MAX
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunBoard
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunConfigInfo
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunDeviceInfo
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunLogBuffer
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunLogChunk
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunLogLine
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunSessionInfo
import dev.ccm.orrery.remote.feature.viewers.domain.run.crashExcerpt
import dev.ccm.orrery.remote.feature.viewers.domain.run.markCrash
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RunModelTest {
    private fun session(id: String, state: String, cwd: String = ROOT, failure: String? = null): JsonObject = buildJsonObject {
        put("id", id)
        put("configName", "app $id")
        put("state", state)
        put("cwd", cwd)
        if (failure != null) put("failure", buildJsonObject { put("code", failure) })
    }

    private fun sessionEvent(s: JsonObject) = buildJsonObject {
        put("t", "run.event")
        put("event", buildJsonObject { put("type", "session"); put("session", s) })
    }

    private fun logEvent(id: String, count: Int, from: Int = 0) = buildJsonObject {
        put("t", "run.event")
        put(
            "event",
            buildJsonObject {
                put("type", "log")
                put("sessionId", id)
                put("lines", buildJsonArray { for (i in from until from + count) add(buildJsonObject { put("text", "line $i"); put("level", "W") }) })
            },
        )
    }

    private fun chunk(vararg texts: Pair<Int, String>, last: Int = texts.maxOfOrNull { it.first } ?: 0, gap: Boolean = false, more: Boolean = false) = RunLogChunk(
        known = true,
        lines = texts.map { RunLogLine(it.first, "app", it.second) },
        last = last,
        gap = gap,
        more = more,
    )

    @Test
    fun configsDevicesAndSessionsParseWithDefaults() {
        val configs = RunConfigInfo.parseAll(buildJsonArray { add(buildJsonObject { put("id", "c1") }); add(buildJsonObject { put("name", "x") }) })
        assertEquals(listOf(RunConfigInfo("c1", "c1", "custom")), configs)
        val devices = RunDeviceInfo.parseAll(
            buildJsonArray {
                add(buildJsonObject { put("id", "d1") })
                add(buildJsonObject { put("id", "d2"); put("state", "offline") })
            },
        )
        assertEquals(listOf(true, false), devices.map { it.ready })
        val parsed = RunSessionInfo.parse(session("s1", "failed", failure = "build"))!!
        assertEquals("build", parsed.failure)
        assertFalse(parsed.live)
        assertNull(RunSessionInfo.parse(buildJsonObject { put("state", "running") }))
        assertTrue(RunSessionInfo.parse(session("s2", "building"))!!.live)
    }

    @Test
    fun boardKeepsOnlySessionsOfThisProjectAndLiveFirst() {
        var board = RunBoard()
        board = board.onEvent(sessionEvent(session("a", "stopped")), ROOT)
        board = board.onEvent(sessionEvent(session("b", "running")), ROOT)
        board = board.onEvent(sessionEvent(session("c", "running", cwd = "C:\\other")), ROOT)
        board = board.onEvent(sessionEvent(session("d", "running", cwd = "")), ROOT)
        assertEquals(listOf("b", "d", "a"), board.ordered.map { it.id })
        val sameRootOtherCase = RunSessionInfo.parse(session("e", "running", cwd = "c:/WORK/alpha/"))!!
        assertTrue(sameRootOtherCase.belongsTo(ROOT))
    }

    @Test
    fun boardLogKeepsOnlyTheLast200Lines() {
        var board = RunBoard()
        board = board.onEvent(logEvent("s", 150), ROOT)
        board = board.onEvent(logEvent("s", 150, from = 150), ROOT)
        val lines = board.logs.getValue("s")
        assertEquals(RUN_LINES_MAX, lines.size)
        assertEquals("line 100", lines.first().text)
        assertEquals("line 299", lines.last().text)
        assertEquals("W", lines.last().level)
        assertEquals("app", lines.last().stream)
    }

    @Test
    fun boardIgnoresUnknownEvents() {
        val board = RunBoard()
        assertEquals(board, board.onEvent(buildJsonObject { put("t", "hello") }, ROOT))
        assertEquals(board, board.onEvent(buildJsonObject { put("t", "run.event"); put("event", buildJsonObject { put("type", "other") }) }, ROOT))
    }

    @Test
    fun crashBlockRunsFromTheStartLineThroughStackFrames() {
        val texts = listOf("ok", "E/flutter: Unhandled Exception: boom", "#0 main (a.dart:1)", "<asynchronous suspension>", "back to normal", "FATAL EXCEPTION: main", "at com.x.Y.z(Y.java:3)", "Caused by: java.lang.Boom", "... 4 more", "next")
        val marked = markCrash(texts.mapIndexed { i, t -> RunLogLine(i, "app", t) })
        assertEquals(listOf(false, true, true, true, false, true, true, true, true, false), marked.map { it.crash })
        assertEquals("FATAL EXCEPTION: main\nat com.x.Y.z(Y.java:3)\nCaused by: java.lang.Boom\n... 4 more", crashExcerpt(marked))
        assertNull(crashExcerpt(markCrash(listOf(RunLogLine(0, "app", "fine")))))
    }

    @Test
    fun crashExcerptIsClippedToLinesAndChars() {
        val lines = markCrash(
            buildList {
                add(RunLogLine(0, "app", "FATAL EXCEPTION: main"))
                for (i in 1..200) add(RunLogLine(i, "app", "at frame $i"))
            },
        )
        assertEquals(80, crashExcerpt(lines)!!.lines().size)
        val wide = markCrash(listOf(RunLogLine(0, "app", "FATAL EXCEPTION " + "x".repeat(7000))))
        assertEquals(6000, crashExcerpt(wide)!!.length)
    }

    @Test
    fun bufferAppendsOnlyNewLinesAndMarksGap() {
        val buffer = RunLogBuffer()
        buffer.add(chunk(1 to "a", 2 to "b", gap = true), first = true)
        buffer.add(chunk(2 to "b", 3 to "c"), first = false)
        assertEquals(listOf("a", "b", "c"), buffer.lines.map { it.text })
        assertEquals(3, buffer.last)
        assertTrue(buffer.gap)
        assertTrue(buffer.known)
    }

    @Test
    fun bufferResetsWhenTheDesktopLogRestarts() {
        val buffer = RunLogBuffer()
        buffer.add(chunk(8 to "old", 9 to "older"), first = true)
        buffer.add(chunk(1 to "new", last = 1), first = false)
        assertEquals(listOf("new"), buffer.lines.map { it.text })
        assertEquals(1, buffer.last)
        buffer.add(chunk(last = 0), first = false)
        assertEquals(1, buffer.lines.size)
        buffer.reset()
        assertTrue(buffer.lines.isEmpty())
        assertEquals(0, buffer.last)
    }

    @Test
    fun bufferKeepsTheLast2000LinesAndTracksCrash() {
        val buffer = RunLogBuffer()
        buffer.add(RunLogChunk(true, (1..2500).map { RunLogLine(it, "app", "l$it") }, 2500, false, false), first = true)
        assertEquals(RUN_LOG_MAX, buffer.lines.size)
        assertEquals("l501", buffer.lines.first().text)
        assertFalse(buffer.hasCrash)
        buffer.add(chunk(2501 to "FATAL EXCEPTION: x"), first = false)
        assertTrue(buffer.hasCrash)
    }

    @Test
    fun chunkParsesAndTolerantOfGarbage() {
        val parsed = RunLogChunk.parse(
            buildJsonObject {
                put("known", true)
                put("last", 5)
                put("more", true)
                put("lines", JsonArray(listOf(buildJsonObject { put("n", 5); put("text", "hi"); put("tag", "T") }, buildJsonObject { put("text", "no n") })))
            },
        )
        assertEquals(1, parsed.lines.size)
        assertEquals("T", parsed.lines.first().tag)
        assertTrue(parsed.more)
        val empty = RunLogChunk.parse(null)
        assertFalse(empty.known)
        assertNotNull(empty.lines)
    }
}

package dev.ccm.orrery.remote.feature.terminal.domain

import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Test

class TerminalStatusTest {
    private fun ev(type: String, vararg p: Pair<String, Any>) = buildJsonObject {
        put("t", JsonPrimitive(type))
        for ((k, v) in p) put(k, if (v is Number) JsonPrimitive(v) else JsonPrimitive(v.toString()))
    }

    @Test
    fun eventsMoveTheStatusLikeTheFlutterPane() {
        var s = TerminalStatus(80, 24)
        s = s.on(ev("pty.exit", "code" to 2))
        assertEquals(TerminalStatus(80, 24, exited = true, exitCode = 2), s)
        s = s.on(ev("pty.error", "error" to "gone"))
        assertEquals("gone", s.error)
        s = s.on(ev("pty.ready", "cols" to 100, "rows" to 30))
        assertEquals(TerminalStatus(100, 30), s)
        s = s.on(ev("pty.resized", "cols" to 90, "rows" to 20))
        assertEquals(TerminalStatus(90, 20), s)
        s = s.on(ev("pty.snapshot", "cols" to 0, "rows" to 20, "data" to ""))
        assertEquals(TerminalStatus(90, 20), s)
        s = s.on(ev("pty.queued", "bytes" to 5))
        assertEquals(5, s.queued)
        s = s.on(ev("pty.flushed", "bytes" to 5))
        assertEquals(0, s.queued)
        assertEquals("internal", s.on(ev("pty.error")).error)
    }
}

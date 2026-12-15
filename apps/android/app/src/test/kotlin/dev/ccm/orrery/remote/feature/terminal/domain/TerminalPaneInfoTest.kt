package dev.ccm.orrery.remote.feature.terminal.domain

import dev.ccm.orrery.remote.core.prefs.ViewPrefs
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class TerminalPaneInfoTest {
    private fun j(text: String): JsonObject = Json.parseToJsonElement(text).jsonObject

    private val ws = j(
        """{"tabs":[{"key":"t1","panes":[
            {"key":"a","kind":"term","title":"agent","rail":"asked","waitText":"Bash: ls","sessionId":"s1","terminalId":"t-a","agent":"claude","branch":"main","subagents":2},
            {"key":"f","kind":"file","title":"README.md"},
            {"key":"x"}
        ]}]}""",
    )

    @Test
    fun findsAndParsesPanes() {
        val a = TerminalPaneInfo.find(ws, "a")!!
        assertTrue(a.isAsked)
        assertTrue(a.canAttach)
        assertEquals("Bash: ls", a.waitText)
        assertEquals(2, a.subagents)
        assertFalse(TerminalPaneInfo.find(ws, "f")!!.canAttach)
        val x = TerminalPaneInfo.find(ws, "x")!!
        assertEquals("x", x.title)
        assertEquals("term", x.kind)
        assertFalse(x.canAttach)
        assertNull(TerminalPaneInfo.find(ws, "zz"))
        assertEquals(3, TerminalPaneInfo.all(ws).size)
    }

    @Test
    fun factsComeFromTheMainAgentAndTerminal() {
        val snap = j(
            """{"agents":[{"terminalId":"t-a","role":"sub","currentTool":"Read"},{"terminalId":"t-a","role":"main","currentTool":"Bash","currentToolSummary":"npm test","currentToolStartedAt":"2026-11-12T08:59:00.000Z"}],
               "terminals":[{"id":"t-a","statusSince":"2026-11-12T08:59:00.000Z"}]}""",
        )
        val facts = TerminalPaneFacts.of(snap, "t-a")
        assertTrue(facts.hasTool)
        assertEquals("Bash", facts.tool)
        assertEquals("npm test", facts.toolSummary)
        assertEquals(java.time.Instant.parse("2026-11-12T08:59:00Z").toEpochMilli(), facts.statusSinceMillis)
        assertEquals(TerminalPaneFacts.None, TerminalPaneFacts.of(null, "t-a"))
        assertFalse(TerminalPaneFacts.of(snap, "t-b").hasTool)
    }

    @Test
    fun terminalFontsRoundTripInViewPrefsAndDropJunk() {
        val prefs = ViewPrefs(termFonts = mapOf("a" to 14.5f))
        assertEquals(mapOf("a" to 14.5f), ViewPrefs.fromJson(prefs.toJson()).termFonts)
        val junk = j("""{"termFonts":{"a":"12","b":-3,"c":9.0}}""")
        assertEquals(mapOf("c" to 9f), ViewPrefs.fromJson(junk).termFonts)
    }
}

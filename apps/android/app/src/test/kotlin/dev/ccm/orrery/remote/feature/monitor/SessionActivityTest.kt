package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.feature.monitor.domain.ACTIVITY_SHOWN
import dev.ccm.orrery.remote.feature.monitor.domain.isBadActivity
import dev.ccm.orrery.remote.feature.monitor.domain.parseActivity
import kotlinx.serialization.json.JsonArray
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SessionActivityTest {
    private fun activity(): JsonArray = scenarioSnapshot()["activity"] as JsonArray

    @Test
    fun newestFirstAndOnlyThisTerminal() {
        val items = parseActivity(activity(), "t-a")
        assertEquals(listOf("e5", "e4", "e2", "e1"), items.map { it.id })
    }

    @Test
    fun detailsFollowKind() {
        val items = parseActivity(activity(), "t-a").associateBy { it.id }
        assertEquals("Bash, exit 1", items.getValue("e5").detail)
        assertEquals("Explore, Dựng khung điện thoại", items.getValue("e4").detail)
        assertEquals("Edit", items.getValue("e2").detail)
        assertNull(items.getValue("e1").detail)
        assertEquals("waiting, npm test", parseActivity(activity(), "t-b").single().detail)
    }

    @Test
    fun capsAtTwelveAndSkipsBrokenEntries() {
        val rows = (0 until 30).joinToString(",") { """{"id":"e$it","terminalId":"t","kind":"turn.started","at":"2026-12-15T10:00:00Z"}""" }
        val raw = json("""{"a":[$rows,"junk",{"terminalId":"t","kind":"x"},{"terminalId":"t","at":"2026-12-15T10:00:00Z"}]}""")["a"]
        val items = parseActivity(raw, "t")
        assertEquals(ACTIVITY_SHOWN, items.size)
        assertEquals("e29", items.first().id)
    }

    @Test
    fun missingIdUsesIndexAndLongDetailIsTruncated() {
        val long = "y ".repeat(200)
        val raw = json("""{"a":[{"terminalId":"t","kind":"turn.failed","at":"2026-12-15T10:00:00Z","data":{"error":"$long"}}]}""")["a"]
        val item = parseActivity(raw, "t").single()
        assertEquals("0", item.id)
        assertEquals(161, item.detail!!.length)
        assertTrue(item.detail!!.endsWith("…"))
    }

    @Test
    fun nonListGivesEmpty() {
        assertTrue(parseActivity(null, "t").isEmpty())
        assertTrue(parseActivity(json("""{"a":1}""")["a"], "t").isEmpty())
    }

    @Test
    fun badKinds() {
        assertTrue(isBadActivity("tool.failed"))
        assertTrue(isBadActivity("sensitive"))
        assertTrue(isBadActivity("launch.failed"))
        assertFalse(isBadActivity("turn.completed"))
    }
}

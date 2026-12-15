package dev.ccm.orrery.remote.feature.checklist

import dev.ccm.orrery.remote.feature.checklist.domain.CHECKLIST_POLL_MS
import dev.ccm.orrery.remote.feature.checklist.domain.CHECKLIST_SLOW_POLL_MS
import dev.ccm.orrery.remote.feature.checklist.domain.CheckView
import dev.ccm.orrery.remote.feature.checklist.domain.ChecklistData
import dev.ccm.orrery.remote.feature.checklist.domain.checklistBaseName
import dev.ccm.orrery.remote.feature.checklist.domain.pollDelay
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ChecklistModelTest {
    private fun parse(state: String, head: String) = ChecklistData.parse(listData(state = state, checkHead = "aaa1111", head = head))

    @Test
    fun keepsAResultOnlyForTheCommitItRanOn() {
        assertEquals(CheckView.Pass, parse("pass", "aaa1111").view)
        assertEquals(CheckView.Fail, parse("fail", "aaa1111").view)
        assertEquals(CheckView.Stale, parse("pass", "bbb2222").view)
        assertEquals(CheckView.Running, parse("running", "bbb2222").view)
        assertEquals(CheckView.Idle, parse("idle", "aaa1111").view)
        assertEquals(CheckView.None, ChecklistData.parse(listData(script = "")).view)
    }

    @Test
    fun isReadyOnlyWithNothingOpenAndAPassingCheck() {
        val done = listOf(item("t1", "a", true))
        val open = listOf(item("t1", "a", true), item("t2", "b", false))
        assertTrue(ChecklistData.parse(listData(items = done, state = "pass")).ready)
        assertFalse(ChecklistData.parse(listData(items = open, state = "pass")).ready)
        assertFalse(ChecklistData.parse(listData(items = done, state = "fail")).ready)
        assertEquals(1, ChecklistData.parse(listData(items = open)).open)
    }

    @Test
    fun dropsMalformedRowsAndToleratesAMissingCheck() {
        val data = ChecklistData.parse(
            buildJsonObject {
                put(
                    "items",
                    JsonArray(
                        listOf(
                            buildJsonObject { put("id", "t1"); put("text", "ok"); put("done", true); put("by", "agent") },
                            buildJsonObject { put("id", 5); put("text", "bad") },
                            JsonPrimitive("junk"),
                        ),
                    ),
                )
            },
        )
        assertEquals(1, data.items.size)
        assertTrue(data.items.single().byAgent)
        assertEquals(CheckView.None, data.view)
        assertFalse(data.canRun)
    }

    @Test
    fun readsOnlyTheFirst50Items() {
        val data = ChecklistData.parse(listData(items = (1..80).map { item("t$it", "x", false) }))
        assertEquals(50, data.items.size)
    }

    @Test
    fun pollsEvery3SecondsThenEvery30SecondsAfter200Ticks() {
        assertEquals(CHECKLIST_POLL_MS, pollDelay(0))
        assertEquals(CHECKLIST_POLL_MS, pollDelay(199))
        assertEquals(CHECKLIST_SLOW_POLL_MS, pollDelay(200))
    }

    @Test
    fun baseNameHandlesBothSeparators() {
        assertEquals("alpha", checklistBaseName("C:\\work\\alpha"))
        assertEquals("alpha", checklistBaseName("/w/alpha/"))
        assertEquals("alpha", checklistBaseName("alpha"))
    }
}

package dev.ccm.orrery.remote.feature.chat.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RowMenuTest {
    private fun pane(rail: String = "asked", menu: JsonObject? = menuJson(), kind: String = "term"): ChatPane =
        ChatWorkspace.parse(workspaceJson(listOf(tabJson("t", listOf(paneJson("a", rail = rail, menu = menu, kind = kind)))))).tabs.single().panes.single()

    private fun custom(items: List<JsonObject>): JsonObject = buildJsonObject {
        put("sig", "s1")
        put("kind", "ask")
        put("question", "q")
        put("items", JsonArray(items))
    }

    private fun item(index: Int, label: String, extra: JsonObject.() -> JsonObject = { this }): JsonObject =
        buildJsonObject { put("index", index); put("label", label) }.extra()

    @Test
    fun twoOrThreeSimpleChoicesAreInline() {
        val plan = rowMenuPlan(pane())!!
        assertTrue(plan.inline)
        assertEquals(listOf("Yes", "No"), plan.choices.map { it.label })
        assertTrue(rowMenuPlan(pane(menu = menuJson(labels = listOf("a", "b", "c"))))!!.inline)
    }

    @Test
    fun moreThanThreeFallsBackToOpen() {
        val plan = rowMenuPlan(pane(menu = menuJson(labels = listOf("a", "b", "c", "d"))))!!
        assertFalse(plan.inline)
    }

    @Test
    fun freeTextOptionIsNotAChoice() {
        val menu = custom(listOf(item(1, "Yes"), buildJsonObject { put("index", 2); put("label", "Other"); put("other", true) }))
        val plan = rowMenuPlan(pane(menu = menu))!!
        assertEquals(listOf("Yes"), plan.choices.map { it.label })
    }

    @Test
    fun multiSelectAndSubmitAreNotInline() {
        val multi = custom(listOf(buildJsonObject { put("index", 1); put("label", "A"); put("checked", true) }, item(2, "B")))
        assertFalse(rowMenuPlan(pane(menu = multi))!!.inline)
        val submit = custom(listOf(item(1, "A"), buildJsonObject { put("index", 2); put("label", "Submit"); put("submit", true) }))
        assertFalse(rowMenuPlan(pane(menu = submit))!!.inline)
    }

    @Test
    fun labelsAreCutToTwentyFour() {
        val plan = rowMenuPlan(pane(menu = custom(listOf(item(1, "x".repeat(40))))))!!
        assertEquals(24, plan.choices.single().label.length)
    }

    @Test
    fun noPlanWithoutMenuOrWhenNotWaiting() {
        assertNull(rowMenuPlan(pane(menu = null)))
        assertNull(rowMenuPlan(pane(rail = "working")))
        assertNotNull(rowMenuPlan(pane()))
    }
}

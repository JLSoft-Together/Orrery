package dev.ccm.orrery.remote.feature.inbox

import dev.ccm.orrery.remote.feature.inbox.domain.MachineInbox
import dev.ccm.orrery.remote.feature.inbox.domain.buildInboxRows
import dev.ccm.orrery.remote.feature.inbox.domain.groupInboxRows
import dev.ccm.orrery.remote.feature.inbox.domain.mergeInbox
import dev.ccm.orrery.remote.feature.inbox.domain.parseInboxWorkspace
import dev.ccm.orrery.remote.feature.queue.menuJson
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

fun inboxPane(
    key: String,
    rail: String = "idle",
    attention: String? = null,
    reason: String? = null,
    since: String? = null,
    menu: JsonObject? = null,
): JsonObject = buildJsonObject {
    put("key", JsonPrimitive(key))
    put("kind", JsonPrimitive("term"))
    put("title", JsonPrimitive("pane $key"))
    put("rail", JsonPrimitive(rail))
    put("agent", JsonPrimitive("claude"))
    attention?.let { put("attention", JsonPrimitive(it)) }
    if (reason != null) {
        put(
            "inbox",
            buildJsonObject {
                put("reason", JsonPrimitive(reason))
                since?.let { put("since", JsonPrimitive(it)) }
            },
        )
    }
    menu?.let { put("menu", it) }
}

fun inboxWorkspace(vararg panes: JsonObject, inbox: Boolean = false): JsonObject = buildJsonObject {
    put("inbox", JsonPrimitive(inbox))
    put(
        "tabs",
        JsonArray(
            listOf(
                buildJsonObject {
                    put("key", JsonPrimitive("t1"))
                    put("project", JsonPrimitive("/work/api"))
                    put("panes", JsonArray(panes.toList()))
                },
            ),
        ),
    )
}

class InboxModelTest {
    @Test
    fun attentionModeDerivesRowsAndOrder() {
        val ws = parseInboxWorkspace(
            inboxWorkspace(
                inboxPane("done", rail = "done"),
                inboxPane("ask", rail = "asked"),
                inboxPane("fail", rail = "failed"),
                inboxPane("q", attention = "waiting"),
                inboxPane("idle"),
            ),
        )
        val rows = buildInboxRows(ws)
        assertEquals(listOf("ask", "q", "fail", "done"), rows.map { it.pane.key })
        assertEquals(listOf("permission", "question", "error", "done"), groupInboxRows(rows).map { it.first })
        assertEquals("api", rows.first().tab.displayName)
    }

    @Test
    fun inboxModeUsesReasonAndSince() {
        val ws = parseInboxWorkspace(
            inboxWorkspace(
                inboxPane("late", reason = "question", since = "2026-12-16T10:00:00Z"),
                inboxPane("early", reason = "question", since = "2026-12-16T09:00:00Z"),
                inboxPane("none", reason = "question"),
                inboxPane("loop", reason = "loop"),
                inboxPane("skip", rail = "asked"),
                inbox = true,
            ),
        )
        assertEquals(listOf("early", "late", "none", "loop"), buildInboxRows(ws).map { it.pane.key })
    }

    @Test
    fun mergeSortsGroupsHidesAndDropsDoneInAttentionMode() {
        val a = MachineInbox("a", "Mac", parseInboxWorkspace(inboxWorkspace(inboxPane("p1", rail = "asked", menu = menuJson("s1")), inboxPane("d", rail = "done"))), live = true)
        val b = MachineInbox("b", "PC", parseInboxWorkspace(inboxWorkspace(inboxPane("p2", rail = "failed"), inboxPane("p3", rail = "asked"))), live = false)
        val all = mergeInbox(listOf(a, b))
        assertEquals(listOf("a|p1", "b|p3", "b|p2"), all.rows.map { it.machineId + "|" + it.row.pane.key })
        assertEquals(3, all.waiting)
        val hidden = mergeInbox(listOf(a, b), setOf(all.rows.first().key))
        assertEquals(2, hidden.rows.size)
    }

    @Test
    fun inlineChoicesOnlyWhenLiveAskedAndAllowed() {
        val ws = parseInboxWorkspace(inboxWorkspace(inboxPane("p1", rail = "asked", menu = menuJson("s1"))))
        val live = mergeInbox(listOf(MachineInbox("a", "Mac", ws, live = true))).rows.single()
        assertEquals(listOf("Yes", "No"), live.inlineChoices.map { it.label })
        val stale = mergeInbox(listOf(MachineInbox("a", "Mac", ws, live = false))).rows.single()
        assertTrue(stale.inlineChoices.isEmpty())
        val view = mergeInbox(listOf(MachineInbox("a", "Mac", ws, live = true, canChat = false))).rows.single()
        assertFalse(view.inlineChoices.isNotEmpty())
        assertEquals("a|p1|m:s1", live.key)
    }
}

package dev.ccm.orrery.remote.feature.home.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import dev.ccm.orrery.remote.remote.store.isTrue
import kotlinx.serialization.json.JsonObject

data class PaneTally(val panes: Int = 0, val working: Int = 0, val idle: Int = 0, val needs: Int = 0) {
    val chipTotal: Int
        get() = working + idle + needs

    companion object {
        val None = PaneTally()
    }
}

private val WAITING_GROUPS = setOf("menu", "permission", "question", "clash", "error")
private val ERROR_REASONS = setOf("failed", "loop", "checks", "stuck")
private val INBOX_REASONS = setOf("menu", "permission", "question", "clash", "failed", "loop", "checks", "stuck", "note", "done")

private class PaneFacts(val rail: String, val attention: String?, val inboxReason: String?)

private fun nonEmpty(value: String?): String? = value?.takeIf { it.isNotEmpty() }

private fun panesOf(workspace: JsonObject?): List<PaneFacts> {
    val out = ArrayList<PaneFacts>()
    for (tab in workspace?.get("tabs").asArray().orEmpty()) {
        val tabObject = tab.asObject() ?: continue
        if (tabObject["key"].asString() == null) continue
        val byKey = LinkedHashMap<String, PaneFacts>()
        for (pane in tabObject["panes"].asArray().orEmpty()) {
            val obj = pane.asObject() ?: continue
            val key = obj["key"].asString() ?: continue
            val reason = obj["inbox"].asObject()?.get("reason").asString()?.takeIf { it in INBOX_REASONS }
            byKey[key] = PaneFacts(nonEmpty(obj["rail"].asString()) ?: "idle", nonEmpty(obj["attention"].asString()), reason)
        }
        out += byKey.values
    }
    return out
}

fun tallyOf(workspace: JsonObject?): PaneTally {
    val panes = panesOf(workspace)
    return PaneTally(
        panes = panes.size,
        working = panes.count { it.rail == "working" || it.rail == "subagents" },
        idle = panes.count { it.rail !in KNOWN_RAILS },
        needs = panes.count { it.rail == "asked" || it.rail == "failed" },
    )
}

private val KNOWN_RAILS = setOf("failed", "asked", "ended", "working", "subagents", "done", "starting", "parked")

private fun groupOf(reason: String): String = if (reason in ERROR_REASONS) "error" else reason

fun inboxWaitingOf(workspace: JsonObject?): Int {
    val inboxMode = workspace?.get("inbox").isTrue()
    return panesOf(workspace).count { pane ->
        val reason = if (inboxMode) {
            pane.inboxReason
        } else {
            when {
                pane.rail == "failed" -> "failed"
                pane.rail == "asked" -> "permission"
                pane.attention == "waiting" -> "question"
                else -> null
            }
        }
        reason != null && groupOf(reason) in WAITING_GROUPS
    }
}

package dev.ccm.orrery.remote.feature.pipeline.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.JsonPrimitive

data class PaneRef(val key: String, val isAgent: Boolean, val sessionId: String?)

fun findPane(workspace: JsonObject?, key: String): PaneRef? {
    for (tab in workspace?.get("tabs").asArray().orEmpty()) {
        for (item in tab.asObject()?.get("panes").asArray().orEmpty()) {
            val pane = item.asObject() ?: continue
            if (pane["key"].asString() != key) continue
            val kind = pane["kind"].asString()?.takeIf { it.isNotEmpty() } ?: "term"
            val agent = pane["agent"].asString()
            return PaneRef(
                key = key,
                isAgent = kind == "term" && (agent == "claude" || agent == "codex"),
                sessionId = pane["sessionId"].asString()?.takeIf { it.isNotEmpty() },
            )
        }
    }
    return null
}

fun mergeFields(paneKey: String, n: String): JsonObject = buildJsonObject {
    put("paneKey", JsonPrimitive(paneKey))
    put("n", JsonPrimitive(n))
}

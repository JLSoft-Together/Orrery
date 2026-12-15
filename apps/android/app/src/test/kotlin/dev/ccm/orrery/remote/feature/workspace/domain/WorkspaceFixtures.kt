package dev.ccm.orrery.remote.feature.workspace.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

fun pane(
    key: String,
    rail: String? = null,
    attention: String? = null,
    agent: String? = "claude",
    terminalId: String? = "t-$key",
    sessionId: String? = "s-$key",
    title: String? = null,
    subagents: Int = 0,
    waitText: String? = null,
    branch: String? = null,
    inbox: String? = null,
): JsonObject = buildJsonObject {
    put("key", JsonPrimitive(key))
    put("kind", JsonPrimitive("term"))
    title?.let { put("title", JsonPrimitive(it)) }
    rail?.let { put("rail", JsonPrimitive(it)) }
    attention?.let { put("attention", JsonPrimitive(it)) }
    agent?.let { put("agent", JsonPrimitive(it)) }
    terminalId?.let { put("terminalId", JsonPrimitive(it)) }
    sessionId?.let { put("sessionId", JsonPrimitive(it)) }
    waitText?.let { put("waitText", JsonPrimitive(it)) }
    branch?.let { put("branch", JsonPrimitive(it)) }
    if (subagents > 0) put("subagents", JsonPrimitive(subagents))
    inbox?.let { put("inbox", buildJsonObject { put("reason", JsonPrimitive(it)) }) }
}

fun tab(key: String, panes: List<JsonObject>, project: String? = null, name: String? = null, tree: JsonElement? = null): JsonObject =
    buildJsonObject {
        put("key", JsonPrimitive(key))
        project?.let { put("project", JsonPrimitive(it)) }
        name?.let { put("name", JsonPrimitive(it)) }
        put("panes", JsonArray(panes))
        tree?.let { put("tree", it) }
    }

fun workspace(tabs: List<JsonObject>, closed: Int = 0, inbox: Boolean = false): JsonObject = buildJsonObject {
    put("tabs", JsonArray(tabs))
    put("closedCount", JsonPrimitive(closed))
    if (inbox) put("inbox", JsonPrimitive(true))
}

fun leaf(key: String): JsonObject = buildJsonObject { put("pane", JsonPrimitive(key)) }

fun split(dir: String, ratio: Double, a: JsonElement, b: JsonElement): JsonObject = buildJsonObject {
    put("dir", JsonPrimitive(dir))
    put("ratio", JsonPrimitive(ratio))
    put("a", a)
    put("b", b)
}

fun nullElement(): JsonElement = JsonNull

fun agentPane(key: String, title: String? = null, rail: String? = null, agent: String = "claude", waitText: String? = null, branch: String? = null): JsonObject =
    pane(key, rail = rail, agent = agent, title = title, waitText = waitText, branch = branch)

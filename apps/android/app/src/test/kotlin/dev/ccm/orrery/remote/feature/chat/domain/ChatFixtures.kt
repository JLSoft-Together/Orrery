package dev.ccm.orrery.remote.feature.chat.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

fun me(id: String, seq: Long, text: String = "hi", rev: Long = 0): JsonObject = buildJsonObject {
    put("id", id)
    put("k", "me")
    put("seq", seq)
    put("rev", rev)
    put("text", text)
}

fun ai(id: String, seq: Long, text: String = "ok", rev: Long = 0): JsonObject = buildJsonObject {
    put("id", id)
    put("k", "ai")
    put("seq", seq)
    put("rev", rev)
    put("text", text)
}

fun filesItem(id: String, seq: Long, vararg paths: String): JsonObject = buildJsonObject {
    put("id", id)
    put("k", "files")
    put("seq", seq)
    put("rev", 0)
    put("root", "/w")
    put("files", JsonArray(paths.map { p -> buildJsonObject { put("path", p); put("add", 1) } }))
}

fun toolsItem(id: String, seq: Long): JsonObject = buildJsonObject {
    put("id", id)
    put("k", "tools")
    put("seq", seq)
    put("rev", 0)
    put("sum", buildJsonObject { put("edit", 2); put("run", 1) })
    put(
        "items",
        JsonArray(
            listOf(
                buildJsonObject { put("tool", "Edit"); put("cat", "edit"); put("target", "auth/google.ts") },
                buildJsonObject { put("tool", "Bash"); put("cat", "run"); put("target", "npm test"); put("err", true) },
            ),
        ),
    )
    put("more", 3)
}

fun sysItem(id: String, seq: Long, kind: String, text: String? = null): JsonObject = buildJsonObject {
    put("id", id)
    put("k", "sys")
    put("seq", seq)
    put("rev", 0)
    put("kind", kind)
    if (text != null) put("text", text)
}

fun page(items: List<JsonElement>, paneKey: String = "a", gen: String = "g1", older: Long? = null, agent: String = "claude"): JsonObject = buildJsonObject {
    put("paneKey", paneKey)
    put("agent", agent)
    put("gen", gen)
    put("items", JsonArray(items))
    put("older", older?.let { JsonPrimitive(it) } ?: JsonNull)
}

fun itemsEvent(items: List<JsonElement>, paneKey: String = "a", gen: String = "g1"): JsonObject = buildJsonObject {
    put("t", "chat.items")
    put("paneKey", paneKey)
    put("gen", gen)
    put("items", JsonArray(items))
}

fun resetEvent(paneKey: String, gen: String): JsonObject = buildJsonObject {
    put("t", "chat.reset")
    put("paneKey", paneKey)
    put("gen", gen)
}

fun pageOf(raw: JsonObject): ChatPage = ChatPage.parse(raw)!!

fun eventOf(raw: JsonObject): ChatEvent = ChatEvent.parse(raw)!!

fun paneJson(
    key: String,
    title: String? = null,
    rail: String = "idle",
    agent: String? = "claude",
    kind: String = "term",
    waitText: String? = null,
    menuQuestion: String? = null,
    menu: JsonObject? = null,
): JsonObject = buildJsonObject {
    put("key", key)
    put("kind", kind)
    if (title != null) put("title", title)
    put("rail", rail)
    if (agent != null) put("agent", agent)
    put("terminalId", "t-$key")
    put("sessionId", "s-$key")
    if (waitText != null) put("waitText", waitText)
    if (menu != null) put("menu", menu) else if (menuQuestion != null) put("menu", buildJsonObject { put("question", menuQuestion) })
}

fun menuJson(sig: String = "abcd", question: String = "Do you want to proceed?", kind: String = "ask", labels: List<String> = listOf("Yes", "No")): JsonObject = buildJsonObject {
    put("sig", sig)
    put("kind", kind)
    put("question", question)
    put("items", JsonArray(labels.mapIndexed { i, label -> buildJsonObject { put("index", i + 1); put("label", label) } }))
}

fun tabJson(key: String, panes: List<JsonObject>, project: String? = null, name: String? = null): JsonObject = buildJsonObject {
    put("key", key)
    if (project != null) put("project", project)
    if (name != null) put("name", name)
    put("panes", JsonArray(panes))
}

fun workspaceJson(tabs: List<JsonObject>): JsonObject = buildJsonObject { put("tabs", JsonArray(tabs)) }

fun snapshotJson(
    terminals: List<JsonObject> = emptyList(),
    agents: List<JsonObject> = emptyList(),
    favorites: List<JsonObject> = emptyList(),
): JsonObject = buildJsonObject {
    put("terminals", JsonArray(terminals))
    put("agents", JsonArray(agents))
    put("favorites", JsonArray(favorites))
}

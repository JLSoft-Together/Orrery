package dev.ccm.orrery.remote.feature.share.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

data class SharePane(val key: String, val title: String, val branch: String?, val root: String?)

private fun JsonElement?.text(): String? = (this as? JsonPrimitive)?.takeIf { it.isString }?.content?.takeIf { it.isNotEmpty() }

fun sharePanes(tabs: JsonArray, chatEnabled: Boolean): List<SharePane> {
    if (!chatEnabled) return emptyList()
    val out = ArrayList<SharePane>()
    for (tab in tabs) {
        val tabObj = tab as? JsonObject ?: continue
        val project = tabObj["project"].text()
        for (pane in tabObj["panes"] as? JsonArray ?: JsonArray(emptyList())) {
            val obj = pane as? JsonObject ?: continue
            val key = obj["key"].text() ?: continue
            val agent = obj["agent"].text()
            if ((obj["kind"].text() ?: "term") != "term" || (agent != "claude" && agent != "codex")) continue
            val cwd = obj["cwd"].text()
            out += SharePane(key, obj["title"].text() ?: key, obj["branch"].text(), project ?: cwd)
        }
    }
    return out
}

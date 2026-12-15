package dev.ccm.orrery.remote.feature.monitor.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import kotlinx.serialization.json.JsonElement

const val ACTIVITY_SHOWN = 12
private const val DETAIL_MAX = 160

data class ActivityItem(val id: String, val kind: String, val atMillis: Long, val detail: String?)

private fun detailOf(kind: String, data: Map<String, JsonElement>): String? {
    fun s(key: String) = str(data[key])
    val parts = when (kind) {
        "tool.started", "tool.failed" -> listOf(s("tool"), s("error"))
        "agent.started", "agent.completed", "agent.failed", "agent.cancelled" -> listOf(s("agentType"), s("description"), s("error"))
        "terminal.renamed" -> listOf(s("to") ?: s("title"))
        "terminal.status" -> listOf(s("to"), s("waitingFor"))
        else -> listOf(s("title"), s("description"), s("error"))
    }
    val text = parts.filterNotNull().filter { it.isNotEmpty() }.joinToString(", ")
    if (text.isEmpty()) return null
    val line = text.replace(Regex("\\s+"), " ")
    return if (line.length > DETAIL_MAX) line.substring(0, DETAIL_MAX) + "…" else line
}

fun parseActivity(raw: JsonElement?, terminalId: String): List<ActivityItem> {
    val list = raw.asArray() ?: return emptyList()
    val out = ArrayList<ActivityItem>()
    var i = list.size - 1
    while (i >= 0 && out.size < ACTIVITY_SHOWN) {
        val e = list[i].asObject()
        if (e != null && str(e["terminalId"]) == terminalId) {
            val at = parseIsoMillis(str(e["at"]))
            val kind = str(e["kind"])
            if (at != null && kind != null) {
                out.add(ActivityItem(str(e["id"]) ?: i.toString(), kind, at, e["data"].asObject()?.let { detailOf(kind, it) }))
            }
        }
        i--
    }
    return out
}

fun isBadActivity(kind: String): Boolean = kind.endsWith(".failed") || kind == "sensitive" || kind == "launch.failed"

package dev.ccm.orrery.remote.feature.workspace.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import java.time.Instant
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

data class PaneFacts(
    val tool: String? = null,
    val toolSummary: String? = null,
    val toolSinceMillis: Long? = null,
    val statusSinceMillis: Long? = null,
    val alias: String? = null,
) {
    val hasTool: Boolean get() = !tool.isNullOrEmpty()

    companion object {
        val None = PaneFacts()

        fun of(snapshot: JsonObject?, terminalId: String?): PaneFacts {
            if (snapshot == null || terminalId == null) return None
            var tool: String? = null
            var summary: String? = null
            var toolSince: Long? = null
            for (agent in snapshot["agents"].asArray().orEmpty()) {
                val obj = agent.asObject() ?: continue
                if (obj["terminalId"].asString() != terminalId) continue
                if (obj["role"].asString() != "main") continue
                val name = obj["currentTool"].asString()
                if (!name.isNullOrEmpty()) {
                    tool = name
                    summary = obj["currentToolSummary"].asString()?.takeIf { it.isNotEmpty() }
                    toolSince = timeOf(obj["currentToolStartedAt"])
                }
                break
            }
            var statusSince: Long? = null
            var alias: String? = null
            for (term in snapshot["terminals"].asArray().orEmpty()) {
                val obj = term.asObject() ?: continue
                if (obj["id"].asString() == terminalId) {
                    statusSince = timeOf(obj["statusSince"])
                    alias = obj["alias"].asString()?.takeIf { it.isNotEmpty() }
                    break
                }
            }
            return PaneFacts(tool, summary, toolSince, statusSince, alias)
        }

        private fun timeOf(value: JsonElement?): Long? =
            value.asString()?.let { runCatching { Instant.parse(it).toEpochMilli() }.getOrNull() }
    }
}

fun sessionAliases(snapshot: JsonObject?): Map<String, String> {
    val out = LinkedHashMap<String, String>()
    for (term in snapshot?.get("terminals").asArray().orEmpty()) {
        val obj = term.asObject() ?: continue
        val id = obj["id"].asString() ?: continue
        val alias = obj["alias"].asString() ?: continue
        if (alias.isNotEmpty()) out[id] = alias
    }
    return out
}

fun factsFor(snapshot: JsonObject?, model: WorkspaceModel): Map<String, PaneFacts> {
    val out = HashMap<String, PaneFacts>()
    for (pane in model.panes) {
        val id = pane.terminalId ?: continue
        val facts = PaneFacts.of(snapshot, id)
        if (facts != PaneFacts.None) out[id] = facts
    }
    return out
}

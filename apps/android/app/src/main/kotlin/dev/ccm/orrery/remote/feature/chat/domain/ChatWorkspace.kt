package dev.ccm.orrery.remote.feature.chat.domain

import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import java.time.Instant
import java.time.LocalDateTime
import java.time.OffsetDateTime
import java.time.ZoneId
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

enum class PaneRail { Failed, Asked, Ended, Working, Subagents, Done, Starting, Idle, Parked }

fun paneRailOf(value: String?): PaneRail = when (value) {
    "failed" -> PaneRail.Failed
    "asked" -> PaneRail.Asked
    "ended" -> PaneRail.Ended
    "working" -> PaneRail.Working
    "subagents" -> PaneRail.Subagents
    "done" -> PaneRail.Done
    "starting" -> PaneRail.Starting
    "parked" -> PaneRail.Parked
    else -> PaneRail.Idle
}

fun isoMillis(raw: String?): Long? {
    if (raw.isNullOrEmpty()) return null
    val text = raw.trim()
    return runCatching { Instant.parse(text).toEpochMilli() }.getOrNull()
        ?: runCatching { OffsetDateTime.parse(text).toInstant().toEpochMilli() }.getOrNull()
        ?: runCatching { LocalDateTime.parse(text).atZone(ZoneId.systemDefault()).toInstant().toEpochMilli() }.getOrNull()
}

data class ChatPane(
    val key: String,
    val kind: String,
    val title: String,
    val rail: PaneRail,
    val agent: String? = null,
    val cwd: String? = null,
    val waitText: String? = null,
    val terminalId: String? = null,
    val sessionId: String? = null,
    val inboxSinceMillis: Long? = null,
    val menuQuestion: String? = null,
    val menu: RemoteMenu? = null,
) {
    val isTerm: Boolean get() = kind == "term"
    val isAgent: Boolean get() = isTerm && (agent == "claude" || agent == "codex")
    val isAsked: Boolean get() = rail == PaneRail.Asked
    val isRunning: Boolean get() = rail == PaneRail.Working || rail == PaneRail.Subagents
}

data class ChatTab(val key: String, val name: String?, val project: String?, val panes: List<ChatPane>) {
    val displayName: String
        get() {
            if (!name.isNullOrEmpty()) return name
            if (project != null) return baseName(project)
            return if (panes.isEmpty()) key else panes.first().title
        }

    fun pane(paneKey: String): ChatPane? = panes.firstOrNull { it.key == paneKey }
}

data class ChatWorkspace(val tabs: List<ChatTab>) {
    fun tabOfPane(paneKey: String): ChatTab? = tabs.firstOrNull { it.pane(paneKey) != null }

    companion object {
        val Empty = ChatWorkspace(emptyList())

        fun parse(workspace: JsonObject?, aliases: Map<String, String> = emptyMap()): ChatWorkspace {
            if (workspace == null) return Empty
            return ChatWorkspace(workspace["tabs"].asArray().orEmpty().mapNotNull { parseTab(it, aliases) })
        }

        private fun leaves(raw: JsonElement?): List<String> {
            val obj = raw.asObject() ?: return emptyList()
            obj["pane"].asString()?.let { return listOf(it) }
            return leaves(obj["a"]) + leaves(obj["b"])
        }

        private fun text(obj: JsonObject, name: String): String? = obj[name].asString()?.takeIf { it.isNotEmpty() }

        private fun parseTab(raw: JsonElement, aliases: Map<String, String>): ChatTab? {
            val obj = raw.asObject() ?: return null
            val key = obj["key"].asString() ?: return null
            val byKey = LinkedHashMap<String, ChatPane>()
            for (item in obj["panes"].asArray().orEmpty()) {
                val pane = parsePane(item, aliases) ?: continue
                byKey[pane.key] = pane
            }
            val ordered = ArrayList<ChatPane>()
            for (k in leaves(obj["tree"])) byKey.remove(k)?.let { ordered += it }
            ordered.addAll(byKey.values)
            return ChatTab(key, text(obj, "name"), text(obj, "project"), ordered)
        }

        private fun parsePane(raw: JsonElement, aliases: Map<String, String>): ChatPane? {
            val obj = raw.asObject() ?: return null
            val key = obj["key"].asString() ?: return null
            val terminalId = text(obj, "terminalId")
            val inbox = obj["inbox"].asObject()
            return ChatPane(
                key = key,
                kind = text(obj, "kind") ?: "term",
                title = terminalId?.let { aliases[it] } ?: text(obj, "title") ?: key,
                rail = paneRailOf(text(obj, "rail")),
                agent = text(obj, "agent"),
                cwd = text(obj, "cwd"),
                waitText = text(obj, "waitText"),
                terminalId = terminalId,
                sessionId = text(obj, "sessionId"),
                inboxSinceMillis = isoMillis(inbox?.get("since").asString()),
                menuQuestion = obj["menu"].asObject()?.get("question").asString(),
                menu = RemoteMenu.parse(obj["menu"]),
            )
        }
    }
}

fun baseName(path: String): String {
    val trimmed = path.trimEnd('/', '\\')
    val index = trimmed.lastIndexOfAny(charArrayOf('/', '\\'))
    return if (index < 0) trimmed else trimmed.substring(index + 1)
}

package dev.ccm.orrery.remote.feature.terminal.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asNumber
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import java.time.Instant
import java.time.OffsetDateTime
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

data class TerminalPaneInfo(
    val key: String,
    val kind: String = "term",
    val title: String = key,
    val rail: String = "idle",
    val subagents: Int = 0,
    val agent: String? = null,
    val branch: String? = null,
    val waitText: String? = null,
    val sessionId: String? = null,
    val terminalId: String? = null,
) {
    val isTerm: Boolean
        get() = kind == "term"

    val isAsked: Boolean
        get() = rail == "asked"

    val isParked: Boolean
        get() = isTerm && rail == "parked"

    val isOpening: Boolean
        get() = isParked || (isTerm && rail == "starting")

    val canAttach: Boolean
        get() = isTerm && sessionId != null

    companion object {
        fun parse(raw: JsonElement?): TerminalPaneInfo? {
            val obj = raw.asObject() ?: return null
            val key = obj["key"].asString() ?: return null
            fun text(name: String): String? = obj[name].asString()?.takeIf { it.isNotEmpty() }
            return TerminalPaneInfo(
                key = key,
                kind = text("kind") ?: "term",
                title = text("title") ?: key,
                rail = text("rail") ?: "idle",
                subagents = obj["subagents"].asNumber()?.toInt() ?: 0,
                agent = text("agent"),
                branch = text("branch"),
                waitText = text("waitText"),
                sessionId = text("sessionId"),
                terminalId = text("terminalId"),
            )
        }

        fun find(workspace: JsonObject?, paneKey: String): TerminalPaneInfo? {
            for (tab in workspace?.get("tabs").asArray().orEmpty()) {
                for (pane in tab.asObject()?.get("panes").asArray().orEmpty()) {
                    if (pane.asObject()?.get("key").asString() == paneKey) return parse(pane)
                }
            }
            return null
        }

        fun all(workspace: JsonObject?): List<TerminalPaneInfo> =
            workspace?.get("tabs").asArray().orEmpty().flatMap { tab ->
                tab.asObject()?.get("panes").asArray().orEmpty().mapNotNull { parse(it) }
            }
    }
}

data class TerminalPaneFacts(
    val tool: String? = null,
    val toolSummary: String? = null,
    val toolSinceMillis: Long? = null,
    val statusSinceMillis: Long? = null,
) {
    val hasTool: Boolean
        get() = !tool.isNullOrEmpty()

    companion object {
        val None = TerminalPaneFacts()

        fun of(snapshot: JsonObject?, terminalId: String?): TerminalPaneFacts {
            if (snapshot == null || terminalId == null) return None
            var tool: String? = null
            var summary: String? = null
            var toolSince: Long? = null
            for (agent in snapshot["agents"].asArray().orEmpty()) {
                val a = agent.asObject() ?: continue
                if (a["terminalId"].asString() != terminalId) continue
                if (a["role"].asString() != "main") continue
                val name = a["currentTool"].asString()
                if (!name.isNullOrEmpty()) {
                    tool = name
                    summary = a["currentToolSummary"].asString()?.takeIf { it.isNotEmpty() }
                    toolSince = isoMillis(a["currentToolStartedAt"].asString())
                }
                break
            }
            var statusSince: Long? = null
            for (term in snapshot["terminals"].asArray().orEmpty()) {
                val t = term.asObject() ?: continue
                if (t["id"].asString() == terminalId) {
                    statusSince = isoMillis(t["statusSince"].asString())
                    break
                }
            }
            return TerminalPaneFacts(tool, summary, toolSince, statusSince)
        }

        fun isoMillis(raw: String?): Long? {
            if (raw.isNullOrEmpty()) return null
            return runCatching { Instant.parse(raw).toEpochMilli() }.getOrNull()
                ?: runCatching { OffsetDateTime.parse(raw).toInstant().toEpochMilli() }.getOrNull()
        }
    }
}

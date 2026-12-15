package dev.ccm.orrery.remote.feature.deeplink.domain

import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.store.MachineView
import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import java.time.Instant
import kotlinx.serialization.json.JsonObject

data class PanePeek(
    val key: String,
    val title: String,
    val agent: Boolean,
    val running: Boolean,
    val sessionId: String?,
    val menu: RemoteMenu?,
    val sinceMillis: Long?,
    val chatEnabled: Boolean,
)

sealed interface PaneProbe {
    data object Waiting : PaneProbe

    data object Gone : PaneProbe

    data class Found(val pane: PanePeek) : PaneProbe
}

private fun text(obj: JsonObject, name: String): String? = obj[name].asString()?.takeIf { it.isNotEmpty() }

private fun statusSince(snapshot: JsonObject?, terminalId: String?): Long? {
    if (snapshot == null || terminalId == null) return null
    for (term in snapshot["terminals"].asArray().orEmpty()) {
        val obj = term.asObject() ?: continue
        if (obj["id"].asString() != terminalId) continue
        return obj["statusSince"].asString()?.let { runCatching { Instant.parse(it).toEpochMilli() }.getOrNull() }
    }
    return null
}

fun probePane(view: MachineView, paneKey: String): PaneProbe {
    val workspace = view.workspace
    val raw = workspace?.get("tabs").asArray().orEmpty()
        .flatMap { it.asObject()?.get("panes").asArray().orEmpty() }
        .mapNotNull { it.asObject() }
        .firstOrNull { it["key"].asString() == paneKey }
    if (raw == null) return if (workspace != null && !view.stale) PaneProbe.Gone else PaneProbe.Waiting
    val kind = text(raw, "kind") ?: "term"
    val agentName = text(raw, "agent")
    val rail = text(raw, "rail")
    val terminalId = text(raw, "terminalId")
    val agent = kind == "term" && (agentName == "claude" || agentName == "codex")
    return PaneProbe.Found(
        PanePeek(
            key = paneKey,
            title = text(raw, "title") ?: paneKey,
            agent = agent,
            running = agent && (rail == "working" || rail == "subagents"),
            sessionId = text(raw, "sessionId"),
            menu = RemoteMenu.parse(raw["menu"]),
            sinceMillis = statusSince(view.snapshot, terminalId),
            chatEnabled = view.chatEnabled,
        ),
    )
}

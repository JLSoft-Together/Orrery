package dev.ccm.orrery.remote.feature.queue.domain

import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import dev.ccm.orrery.remote.remote.store.isTrue
import java.time.Instant
import java.time.LocalDateTime
import java.time.OffsetDateTime
import java.time.ZoneOffset
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

const val QUEUE_QUESTION_MAX = 300
const val QUEUE_SINCE_MAX = 120

private val INBOX_REASONS = setOf("menu", "permission", "question", "clash", "failed", "loop", "checks", "stuck", "note", "done")

fun parseQueueWorkspace(raw: JsonObject?): QueueWorkspace {
    if (raw == null) return QueueWorkspace.Empty
    return QueueWorkspace(raw["tabs"].asArray().orEmpty().mapNotNull(::parseTab))
}

fun parseIsoMillis(raw: String?): Long? {
    if (raw.isNullOrEmpty()) return null
    runCatching { return Instant.parse(raw).toEpochMilli() }
    runCatching { return OffsetDateTime.parse(raw).toInstant().toEpochMilli() }
    runCatching { return LocalDateTime.parse(raw).toInstant(ZoneOffset.UTC).toEpochMilli() }
    return null
}

private fun parseTab(raw: JsonElement): QueueTab? {
    val obj = raw.asObject() ?: return null
    val key = obj["key"].asString() ?: return null
    val byKey = LinkedHashMap<String, QueuePane>()
    for (item in obj["panes"].asArray().orEmpty()) {
        val pane = parsePane(item) ?: continue
        byKey[pane.key] = pane
    }
    val order = byKey.keys.toList()
    val ordered = ArrayList<QueuePane>()
    for (leaf in leaves(obj["tree"])) byKey.remove(leaf)?.let { ordered += it }
    for (k in order) byKey.remove(k)?.let { ordered += it }
    val name = obj["name"].asString()?.takeIf { it.isNotEmpty() }
    val project = obj["project"].asString()?.takeIf { it.isNotEmpty() }
    val display = name ?: project?.let(::baseName) ?: ordered.firstOrNull()?.title ?: key
    return QueueTab(key, display, ordered)
}

private fun leaves(raw: JsonElement?): List<String> {
    val obj = raw.asObject() ?: return emptyList()
    obj["pane"].asString()?.let { return listOf(it) }
    return leaves(obj["a"]) + leaves(obj["b"])
}

private fun parsePane(raw: JsonElement): QueuePane? {
    val obj = raw.asObject() ?: return null
    val key = obj["key"].asString() ?: return null
    fun text(name: String): String? = obj[name].asString()?.takeIf { it.isNotEmpty() }
    val inbox = obj["inbox"].asObject()
    val reason = inbox?.get("reason").asString()?.takeIf { it in INBOX_REASONS }
    val since = if (reason == null) null else inbox?.get("since").asString()?.takeIf { it.isNotEmpty() }?.take(QUEUE_SINCE_MAX)
    return QueuePane(
        key = key,
        kind = text("kind") ?: "term",
        title = text("title") ?: key,
        asked = text("rail") == "asked",
        snoozed = obj["snoozed"].isTrue(),
        agent = text("agent"),
        waitText = text("waitText"),
        question = text("question")?.take(QUEUE_QUESTION_MAX),
        menu = RemoteMenu.parse(obj["menu"]),
        inboxSinceMillis = parseIsoMillis(since),
        sessionId = text("sessionId"),
    )
}

private fun baseName(path: String): String {
    val trimmed = path.trimEnd('/', '\\')
    val index = trimmed.lastIndexOfAny(charArrayOf('/', '\\'))
    return if (index < 0) trimmed else trimmed.substring(index + 1)
}

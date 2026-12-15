package dev.ccm.orrery.remote.feature.outbox.domain

import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.role.isShellText
import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import java.time.Instant
import java.time.LocalDateTime
import java.time.OffsetDateTime
import java.time.ZoneId
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.longOrNull

const val OUTBOX_TTL_MILLIS = 30 * 60_000L
const val OUTBOX_KEEP_MILLIS = 24 * 60 * 60_000L
const val OUTBOX_MAX_PER_PANE = 10
const val OUTBOX_MAX_TEXT = 2000

enum class StoredState(val code: Int) {
    Queued(0),
    Held(1),
    Forced(2),
    Failed(3),
    ;

    companion object {
        fun of(code: Int): StoredState = entries.firstOrNull { it.code == code } ?: Queued
    }
}

data class OutboxEntry(
    val id: Long,
    val machineId: String,
    val paneKey: String,
    val marker: Long,
    val text: String,
    val createdAt: Long,
    val state: StoredState = StoredState.Queued,
)

sealed interface Verdict {
    data object Send : Verdict

    data object Expired : Verdict

    data object NeedsRole : Verdict

    data object PaneUnknown : Verdict

    data object TurnChanged : Verdict

    data object Skip : Verdict
}

fun verdictOf(entry: OutboxEntry, now: Long, role: DeviceRole, paneMarker: Long?): Verdict {
    if (now - entry.createdAt > OUTBOX_TTL_MILLIS) return Verdict.Expired
    if (entry.state == StoredState.Failed) return Verdict.Skip
    if (!role.canChat || (isShellText(entry.text) && !role.canFull)) return Verdict.NeedsRole
    if (paneMarker == null) return Verdict.PaneUnknown
    if (entry.state == StoredState.Forced) return Verdict.Send
    if (entry.state == StoredState.Held || paneMarker != entry.marker) return Verdict.TurnChanged
    return Verdict.Send
}

fun paneMarkerOf(workspace: JsonObject?, paneKey: String): Long? {
    for (tab in workspace?.get("tabs").asArray().orEmpty()) {
        for (pane in tab.asObject()?.get("panes").asArray().orEmpty()) {
            val obj = pane.asObject() ?: continue
            if (obj["key"].asString() != paneKey) continue
            val inbox = isoMillis(obj["inbox"].asObject()?.get("since").asString())
            val menu = (obj["menu"].asObject()?.get("since") as? JsonPrimitive)?.takeIf { !it.isString }?.longOrNull?.takeIf { it > 0 }
            return inbox ?: menu ?: 0L
        }
    }
    return null
}

fun isoMillis(raw: String?): Long? {
    if (raw.isNullOrEmpty()) return null
    val text = raw.trim()
    return runCatching { Instant.parse(text).toEpochMilli() }.getOrNull()
        ?: runCatching { OffsetDateTime.parse(text).toInstant().toEpochMilli() }.getOrNull()
        ?: runCatching { LocalDateTime.parse(text).atZone(ZoneId.systemDefault()).toInstant().toEpochMilli() }.getOrNull()
}

enum class PendingKind { Waiting, Held, Failed, Expired, NeedsRole }

data class PendingItem(val id: Long, val text: String, val kind: PendingKind, val createdAt: Long)

fun pendingKindOf(entry: OutboxEntry, now: Long, role: DeviceRole): PendingKind = when {
    entry.state == StoredState.Failed -> PendingKind.Failed
    now - entry.createdAt > OUTBOX_TTL_MILLIS -> PendingKind.Expired
    !role.canChat || (isShellText(entry.text) && !role.canFull) -> PendingKind.NeedsRole
    entry.state == StoredState.Held -> PendingKind.Held
    else -> PendingKind.Waiting
}

fun toPending(entries: List<OutboxEntry>, now: Long, role: DeviceRole): List<PendingItem> =
    entries.map { PendingItem(it.id, it.text, pendingKindOf(it, now, role), it.createdAt) }

fun sendableText(raw: String): String? = raw.trim().takeIf { it.isNotEmpty() && it.length <= OUTBOX_MAX_TEXT }

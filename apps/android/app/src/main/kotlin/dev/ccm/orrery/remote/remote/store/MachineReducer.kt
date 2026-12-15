package dev.ccm.orrery.remote.remote.store

import dev.ccm.orrery.remote.remote.cache.CacheEntry
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

object MachineReducer {
    private val SAVE = listOf(StoreEffect.Save)

    fun reduce(state: StoreState, event: JsonObject, nowMillis: Long): Step = when (event["t"].asString()) {
        "hello" -> saved(state.edit { it.copy(hello = JsonObject(event - "re" - "ok")) })
        "device.role" -> deviceRole(state, event)
        "snapshot" -> snapshot(state, event, nowMillis)
        "events" -> events(state, event, nowMillis)
        "limit" -> SizeLimit.parse(event)?.let { limit -> Step(state.edit { it.copy(limit = limit) }) } ?: Step(state)
        "chat.last" -> nextChatLast(state.view.chatLast, event)?.let { next -> Step(state.edit { it.copy(chatLast = next) }) }
            ?: Step(state)
        "ws.snapshot" -> wsSnapshot(state, event, nowMillis)
        "ws.patch" -> wsPatch(state, event, nowMillis)
        "confirm.ask" -> confirmAsk(state, event, nowMillis)
        else -> Step(state)
    }

    fun markStale(state: StoreState): StoreState = state.edit { it.copy(stale = true) }

    fun resyncFailed(state: StoreState, code: String?): StoreState {
        val cleared = state.copy(resyncPending = false)
        return if (code == "limit") cleared.edit { it.copy(limit = SizeLimit(what = "snapshot")) } else cleared
    }

    fun wsGetFailed(state: StoreState): StoreState = state.copy(wsGetPending = false)

    fun dropConfirm(state: StoreState, cid: String): StoreState {
        val remaining = state.view.confirms.filter { it.cid != cid }
        if (remaining.size == state.view.confirms.size) return state
        return state.edit { it.copy(confirms = remaining) }
    }

    fun restore(state: StoreState, entry: CacheEntry): StoreState {
        val view = state.view
        if (view.snapshot != null || view.workspace != null) return state
        return state.copy(
            view = MachineView(
                revision = view.revision + 1,
                snapshot = entry.snapshot,
                seq = entry.seq,
                workspace = entry.workspace,
                wsRev = entry.wsRev,
                hello = entry.hello,
                stale = true,
                fromCache = true,
                updatedAt = entry.savedAt,
            ),
        )
    }

    private fun StoreState.edit(block: (MachineView) -> MachineView): StoreState =
        copy(view = block(view).copy(revision = view.revision + 1))

    private fun saved(state: StoreState): Step = Step(state, SAVE)

    private fun deviceRole(state: StoreState, event: JsonObject): Step {
        val role = event["role"].asString() ?: return Step(state)
        val hello = JsonObject(LinkedHashMap(state.view.hello ?: emptyMap()).apply { put("role", JsonPrimitive(role)) })
        return saved(state.edit { it.copy(hello = hello) })
    }

    private fun snapshot(state: StoreState, event: JsonObject, now: Long): Step {
        val data = event["data"] as? JsonObject
        val seq = event["seq"].asLong()
        if (data == null || seq == null) return saved(state)
        val next = state.copy(resyncPending = false).edit {
            it.copy(
                snapshot = data,
                seq = seq,
                trimmed = SnapshotTrim.parse(event["trimmed"]),
                limit = null,
                stale = false,
                fromCache = false,
                updatedAt = now,
            )
        }
        return saved(next)
    }

    private fun events(state: StoreState, event: JsonObject, now: Long): Step {
        val seq = event["seq"].asLong()
        val list = event["events"] as? JsonArray
        if (seq == null || list == null) return saved(state)
        val view = state.view
        val current = view.snapshot
        val direct = event["direct"].isTrue()
        if (current == null || view.fromCache) return resync(state)
        if (!direct) {
            if (seq <= view.seq) return saved(state)
            if (seq != view.seq + 1) return resync(state)
        }
        val snap = MonitorReducer.apply(current, list)
        return saved(
            state.edit {
                it.copy(snapshot = snap, seq = if (direct) view.seq else seq, stale = false, updatedAt = now)
            },
        )
    }

    private fun resync(state: StoreState): Step {
        if (state.resyncPending) return saved(state)
        return Step(state.copy(resyncPending = true), listOf(StoreEffect.Resync, StoreEffect.Save))
    }

    private fun wsGet(state: StoreState): Step {
        if (state.wsGetPending) return saved(state)
        return Step(state.copy(wsGetPending = true), listOf(StoreEffect.WsGet, StoreEffect.Save))
    }

    private fun wsSnapshot(state: StoreState, event: JsonObject, now: Long): Step {
        val rev = event["rev"].asLong() ?: return saved(state)
        val workspace = JsonObject(event - "t")
        return saved(state.copy(wsGetPending = false).edit { it.copy(workspace = workspace, wsRev = rev, updatedAt = now) })
    }

    private fun wsPatch(state: StoreState, event: JsonObject, now: Long): Step {
        val rev = event["rev"].asLong()
        val ops = event["ops"] as? JsonArray
        val workspace = state.view.workspace
        if (rev == null || ops == null) return saved(state)
        if (workspace == null) return wsGet(state)
        val current = state.view.wsRev
        if (rev <= current) return saved(state)
        val base = event["base"].asLong()
        val lost = if (base != null) base != current else rev > current + 1
        if (lost) return wsGet(state)
        val result = JsonPatch.apply(workspace, ops)
        val patched = (result as? PatchResult.Ok)?.value as? JsonObject ?: return wsGet(state)
        val next = JsonObject(LinkedHashMap(patched).apply { put("rev", JsonPrimitive(rev)) })
        return saved(state.edit { it.copy(workspace = next, wsRev = rev, updatedAt = now) })
    }

    private fun confirmAsk(state: StoreState, event: JsonObject, now: Long): Step {
        val cid = event["cid"].asString()
        val title = event["title"].asString()
        if (cid == null || title == null) return saved(state)
        val ask = ConfirmAsk(
            cid = cid,
            title = title,
            detail = event["detail"].asString(),
            ok = event["ok"].asString() ?: "OK",
            cancel = event["cancel"].asString() ?: "Cancel",
            receivedAt = now,
        )
        val others = state.view.confirms.filter { it.cid != cid }
        return Step(state.edit { it.copy(confirms = others + ask) }, listOf(StoreEffect.ArmConfirm(cid), StoreEffect.Save))
    }
}

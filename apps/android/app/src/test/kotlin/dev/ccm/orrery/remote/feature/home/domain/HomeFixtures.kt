package dev.ccm.orrery.remote.feature.home.domain

import dev.ccm.orrery.remote.remote.machines.Machine
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.Json

fun key(seed: Int): ByteArray = ByteArray(32) { seed.toByte() }

fun mk(id: String, name: String, seed: Int, at: Long = 100, revoked: Boolean = false, alias: String? = null) =
    Machine(id = id, name = name, mkey = key(seed), pairedAt = at, revoked = revoked, alias = alias)

fun json(text: String): JsonObject = Json.parseToJsonElement(text) as JsonObject

fun pane(key: String, rail: String = "idle", attention: String? = null, inbox: String? = null): String {
    val parts = mutableListOf("\"key\":\"$key\"", "\"rail\":\"$rail\"")
    if (attention != null) parts += "\"attention\":\"$attention\""
    if (inbox != null) parts += "\"inbox\":{\"reason\":\"$inbox\"}"
    return "{" + parts.joinToString(",") + "}"
}

fun workspace(vararg panes: String, inbox: Boolean = false): JsonObject =
    json("{\"inbox\":$inbox,\"tabs\":[{\"key\":\"t1\",\"panes\":[${panes.joinToString(",")}]}]}")

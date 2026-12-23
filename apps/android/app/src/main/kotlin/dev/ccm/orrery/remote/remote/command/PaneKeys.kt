package dev.ccm.orrery.remote.remote.command

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

const val STOP_KEYS = "stop"

val ANSWER_KEYS: Set<String> = setOf("approve", "deny", "stop", "esc") + (1..9).map { it.toString() }

fun keysFields(paneKey: String, keys: String, sinceMillis: Long?): JsonObject = buildJsonObject {
    put("paneKey", JsonPrimitive(paneKey))
    put("keys", JsonPrimitive(keys))
    put("since", JsonPrimitive(sinceMillis ?: 0L))
}

fun menuChoiceFields(paneKey: String, sig: String, index: Int): JsonObject = buildJsonObject {
    put("paneKey", JsonPrimitive(paneKey))
    put("sig", JsonPrimitive(sig))
    put("index", JsonPrimitive(index))
}

suspend fun MachineCommands.sendKeys(paneKey: String, keys: String, sinceMillis: Long?): CommandResult =
    run("ws.keys", keysFields(paneKey, keys, sinceMillis))

suspend fun MachineCommands.sendMenuChoice(paneKey: String, sig: String, index: Int): CommandResult =
    run("ws.menu", menuChoiceFields(paneKey, sig, index))

suspend fun MachineCommands.wakePane(paneKey: String): CommandResult =
    run("ws.wake", buildJsonObject { put("paneKey", JsonPrimitive(paneKey)) })

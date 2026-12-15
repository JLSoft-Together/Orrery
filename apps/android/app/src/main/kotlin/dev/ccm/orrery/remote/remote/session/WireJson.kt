package dev.ccm.orrery.remote.remote.session

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull

object WireJson {
    fun decodeObject(payload: ByteArray): JsonObject? = try {
        Json.parseToJsonElement(payload.toString(Charsets.UTF_8)) as? JsonObject
    } catch (error: IllegalArgumentException) {
        null
    }

    fun encode(value: JsonObject): ByteArray = value.toString().toByteArray(Charsets.UTF_8)
}

fun JsonObject.isOk(): Boolean = (this["ok"] as? JsonPrimitive)?.let { !it.isString && it.booleanOrNull == true } == true

fun JsonObject.stringOf(key: String): String? = (this[key] as? JsonPrimitive)?.takeIf { it.isString }?.content

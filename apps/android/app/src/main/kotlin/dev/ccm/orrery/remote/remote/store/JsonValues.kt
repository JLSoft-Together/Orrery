package dev.ccm.orrery.remote.remote.store

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

fun JsonElement?.asObject(): JsonObject? = this as? JsonObject

fun JsonElement?.asArray(): JsonArray? = this as? JsonArray

fun JsonElement?.asString(): String? {
    val p = this as? JsonPrimitive ?: return null
    return if (p.isString) p.content else null
}

fun JsonElement?.asNumber(): Double? {
    val p = this as? JsonPrimitive ?: return null
    if (p.isString || p is JsonNull) return null
    return p.content.toDoubleOrNull()
}

fun JsonElement?.asLong(): Long? {
    val p = this as? JsonPrimitive ?: return null
    if (p.isString || p is JsonNull) return null
    p.content.toLongOrNull()?.let { return it }
    val d = p.content.toDoubleOrNull() ?: return null
    return if (d.isFinite()) d.toLong() else null
}

fun JsonElement?.asWholeLong(): Long? {
    val p = this as? JsonPrimitive ?: return null
    if (p.isString || p is JsonNull) return null
    p.content.toLongOrNull()?.let { return it }
    val d = p.content.toDoubleOrNull() ?: return null
    return if (d.isFinite() && d == Math.rint(d)) d.toLong() else null
}

fun JsonElement?.isTrue(): Boolean {
    val p = this as? JsonPrimitive ?: return false
    return !p.isString && p.content == "true"
}

fun JsonElement?.orNull(): JsonElement? = if (this is JsonNull) null else this

fun JsonElement?.orJsonNull(): JsonElement = this ?: JsonNull

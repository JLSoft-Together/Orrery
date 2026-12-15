package dev.ccm.orrery.remote.feature.push.domain

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive

const val WAITING_LABEL_MAX = 24
const val WAITING_LABEL_COUNT = 2
const val WAITING_COUNT_MAX = 999
const val CLEAR_KIND = "clear"

data class WaitingUpdate(val count: Int, val labels: List<String> = emptyList())

fun isClearPush(data: Map<String, String>): Boolean = data["k"] == CLEAR_KIND

fun parseWaiting(data: Map<String, String>): WaitingUpdate? {
    if (isClearPush(data)) return WaitingUpdate(0)
    val raw = data["w"]?.trim() ?: return null
    if (!Regex("^[0-9]{1,6}$").matches(raw)) return null
    val count = raw.toInt().coerceAtMost(WAITING_COUNT_MAX)
    if (count == 0) return WaitingUpdate(0)
    return WaitingUpdate(count, parseWaitingLabels(data["wl"]))
}

fun parseWaitingLabels(raw: String?): List<String> {
    if (raw.isNullOrBlank()) return emptyList()
    val items: List<String> = try {
        val value = Json.parseToJsonElement(raw)
        if (value is JsonArray) value.mapNotNull { (it as? JsonPrimitive)?.takeIf { p -> p.isString }?.content } else emptyList()
    } catch (error: Exception) {
        raw.split(Regex("[\\r\\n]+"))
    }
    return items.map { it.trim() }.filter { it.isNotEmpty() }.map { cutCodePoints(it, WAITING_LABEL_MAX) }.take(WAITING_LABEL_COUNT)
}

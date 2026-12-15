package dev.ccm.orrery.remote.remote.store

import kotlinx.serialization.json.JsonElement

fun JsonElement?.cleanText(max: Int): String {
    val raw = asString() ?: return ""
    val spaced = StringBuilder(raw.length)
    raw.codePoints().forEach { spaced.appendCodePoint(if (it < 0x20 || it == 0x7f) 0x20 else it) }
    val points = spaced.toString().trim().codePoints().limit(max.toLong()).toArray()
    return String(points, 0, points.size)
}

fun JsonElement?.cleanCount(max: Long): Long? {
    val number = asNumber() ?: return null
    if (!number.isFinite()) return null
    val value = number.toLong()
    if (value < 0) return null
    return if (value > max) max else value
}

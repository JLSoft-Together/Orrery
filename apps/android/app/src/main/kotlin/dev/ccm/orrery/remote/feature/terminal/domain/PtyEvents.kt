package dev.ccm.orrery.remote.feature.terminal.domain

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.intOrNull

sealed interface PtyItem {
    class Output(val bytes: ByteArray) : PtyItem

    class Event(val event: JsonObject) : PtyItem {
        val type: String? get() = PtyJson.string(event["t"])
    }
}

class PtySnapshot(val columns: Int, val rows: Int, val data: String) {
    companion object {
        fun parse(event: JsonObject): PtySnapshot? {
            val cols = PtyJson.number(event["cols"]) ?: return null
            val rows = PtyJson.number(event["rows"]) ?: return null
            val data = PtyJson.string(event["data"]) ?: return null
            if (cols < 1 || rows < 1) return null
            return PtySnapshot(cols.toInt(), rows.toInt(), data)
        }
    }
}

object PtyJson {
    fun string(value: JsonElement?): String? = (value as? JsonPrimitive)?.takeIf { it.isString }?.content

    fun number(value: JsonElement?): Double? = (value as? JsonPrimitive)?.takeIf { !it.isString }?.doubleOrNull

    fun int(value: JsonElement?): Int? = (value as? JsonPrimitive)?.takeIf { !it.isString }?.intOrNull
}

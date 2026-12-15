package dev.ccm.orrery.remote.remote.store

import kotlin.math.floor
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

data class SnapshotTrim(val activity: Long = 0, val agents: Long = 0, val text: Boolean = false) {
    companion object {
        fun parse(raw: JsonElement?): SnapshotTrim? {
            val map = raw as? JsonObject ?: return null
            val trim = SnapshotTrim(
                activity = count(map["activity"]),
                agents = count(map["agents"]),
                text = map["text"].isTrue(),
            )
            return if (trim.activity > 0 || trim.agents > 0 || trim.text) trim else null
        }
    }
}

data class SizeLimit(val what: String, val bytes: Long = 0, val max: Long = DEFAULT_MAX) {
    companion object {
        const val DEFAULT_MAX: Long = 1L shl 20
        private const val WHAT_MAX = 40

        fun parse(event: JsonObject): SizeLimit? {
            val what = event["what"].asString()
            if (what.isNullOrEmpty()) return null
            val max = count(event["max"])
            return SizeLimit(
                what = if (what.length > WHAT_MAX) what.substring(0, WHAT_MAX) else what,
                bytes = count(event["bytes"]),
                max = if (max > 0) max else DEFAULT_MAX,
            )
        }
    }
}

private fun count(value: JsonElement?): Long {
    val n = value.asNumber() ?: return 0
    if (!n.isFinite() || n <= 0) return 0
    return floor(n).toLong()
}

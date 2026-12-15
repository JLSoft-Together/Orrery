package dev.ccm.orrery.remote.remote.cache

import dev.ccm.orrery.remote.remote.store.asLong
import dev.ccm.orrery.remote.remote.store.asString
import java.util.Base64
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

class CacheEntry(
    val savedAt: Long,
    val seq: Long,
    val wsRev: Long,
    val snapshot: JsonObject? = null,
    val workspace: JsonObject? = null,
    val hello: JsonObject? = null,
    val tails: Map<String, ByteArray> = emptyMap(),
) {
    fun toJson(): JsonObject = buildJsonObject {
        put("savedAt", JsonPrimitive(savedAt))
        put("seq", JsonPrimitive(seq))
        put("wsRev", JsonPrimitive(wsRev))
        put("snapshot", snapshot ?: JsonNull)
        put("workspace", workspace ?: JsonNull)
        put("hello", hello ?: JsonNull)
        val encoder = Base64.getEncoder()
        put("tails", buildJsonObject { for ((key, bytes) in tails) put(key, JsonPrimitive(encoder.encodeToString(bytes))) })
    }

    companion object {
        fun fromJson(raw: JsonElement?): CacheEntry? {
            val map = raw as? JsonObject ?: return null
            val savedAt = map["savedAt"].asLong() ?: return null
            val seq = optionalLong(map["seq"]) ?: return null
            val wsRev = optionalLong(map["wsRev"]) ?: return null
            return CacheEntry(
                savedAt = savedAt,
                seq = seq,
                wsRev = wsRev,
                snapshot = map["snapshot"] as? JsonObject,
                workspace = map["workspace"] as? JsonObject,
                hello = map["hello"] as? JsonObject,
                tails = decodeTails(map["tails"]),
            )
        }

        private fun optionalLong(value: JsonElement?): Long? =
            if (value == null || value is JsonNull) 0L else value.asLong()

        private fun decodeTails(raw: JsonElement?): Map<String, ByteArray> {
            val map = raw as? JsonObject ?: return emptyMap()
            val decoder = Base64.getDecoder()
            val out = LinkedHashMap<String, ByteArray>()
            for ((key, value) in map) {
                val text = value.asString() ?: continue
                try {
                    out[key] = decoder.decode(text)
                } catch (_: IllegalArgumentException) {
                    continue
                }
            }
            return out
        }
    }
}

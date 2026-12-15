package dev.ccm.orrery.remote.feature.push.engine

import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.push.domain.PUSH_WAITING_KEY
import dev.ccm.orrery.remote.feature.push.domain.parseWaiting
import dev.ccm.orrery.remote.feature.push.domain.pushMachinePattern
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.longOrNull

const val PUSH_WAITING_MAX_AGE = 7L * 24 * 60 * 60_000L
const val PUSH_WAITING_MAX_MACHINES = 64

data class PushedWaiting(val count: Int, val at: Long)

suspend fun readPushedWaiting(kv: SecureKv, now: Long): Map<String, PushedWaiting> {
    val raw = try {
        kv.read(PUSH_WAITING_KEY)
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        null
    } ?: return emptyMap()
    val obj = try {
        Json.parseToJsonElement(raw) as? JsonObject
    } catch (error: Exception) {
        null
    } ?: return emptyMap()
    val cutoff = now - PUSH_WAITING_MAX_AGE
    val out = LinkedHashMap<String, PushedWaiting>()
    for ((key, item) in obj) {
        val list = item as? JsonArray ?: continue
        if (list.size != 2) continue
        val count = (list[0] as? JsonPrimitive)?.takeIf { !it.isString }?.longOrNull ?: continue
        val at = (list[1] as? JsonPrimitive)?.takeIf { !it.isString }?.longOrNull ?: continue
        if (count < 0 || at < cutoff) continue
        out[key] = PushedWaiting(count.toInt(), at)
    }
    return out
}

suspend fun recordPushedWaiting(kv: SecureKv, data: Map<String, String>, at: Long): Boolean {
    val machine = data["m"] ?: return false
    if (!pushMachinePattern.matches(machine)) return false
    val update = parseWaiting(data) ?: return false
    val map = LinkedHashMap(readPushedWaiting(kv, at))
    map[machine] = PushedWaiting(update.count, at)
    if (map.size > PUSH_WAITING_MAX_MACHINES) map.minByOrNull { it.value.at }?.let { map.remove(it.key) }
    return try {
        kv.write(
            PUSH_WAITING_KEY,
            buildJsonObject {
                for ((k, v) in map) put(k, buildJsonArray { add(JsonPrimitive(v.count)); add(JsonPrimitive(v.at)) })
            }.toString(),
        )
        true
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        false
    }
}

fun effectiveWaiting(cached: Int, cachedAt: Long?, pushed: PushedWaiting?, live: Boolean): Int {
    if (live || pushed == null) return cached
    if (cachedAt == null || pushed.at > cachedAt) return pushed.count
    return cached
}

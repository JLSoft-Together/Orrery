package dev.ccm.orrery.remote.feature.sleep.domain

import java.time.LocalDate
import java.util.TimeZone
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.longOrNull

const val SLEEP_DEFAULT_START = 23 * 60
const val SLEEP_DEFAULT_END = 7 * 60
const val DAY_MINUTES = 1440
const val DAY_MILLIS = 86_400_000L
const val MINUTE_MILLIS = 60_000L
val sleepWaitingKinds = setOf("permission", "question", "attention")
val sleepTallyKinds = setOf("done", "error")
private val alwaysLoud = setOf("security", "open", "apk", "test")

fun interface ZoneOffsets {
    fun at(epochMillis: Long): Long

    companion object {
        val Device = ZoneOffsets { TimeZone.getDefault().getOffset(it).toLong() }
    }
}

data class SleepConfig(
    val enabled: Boolean = false,
    val startMin: Int = SLEEP_DEFAULT_START,
    val endMin: Int = SLEEP_DEFAULT_END,
    val keepWaiting: Boolean = false,
    val keepError: Boolean = false,
) {
    val lengthMin: Int get() = Math.floorMod(endMin - startMin, DAY_MINUTES)

    fun encode(): String = buildJsonObject {
        put("on", JsonPrimitive(enabled))
        put("s", JsonPrimitive(startMin))
        put("e", JsonPrimitive(endMin))
        put("w", JsonPrimitive(keepWaiting))
        put("x", JsonPrimitive(keepError))
    }.toString()

    companion object {
        fun decode(raw: String?): SleepConfig {
            val obj = parse(raw) ?: return SleepConfig()
            fun minute(key: String, fallback: Int): Int = (obj[key] as? JsonPrimitive)?.intOrNull?.takeIf { it in 0 until DAY_MINUTES } ?: fallback
            fun flag(key: String): Boolean = (obj[key] as? JsonPrimitive)?.booleanOrNull == true
            return SleepConfig(flag("on"), minute("s", SLEEP_DEFAULT_START), minute("e", SLEEP_DEFAULT_END), flag("w"), flag("x"))
        }
    }
}

private fun parse(raw: String?): JsonObject? {
    if (raw == null) return null
    return try {
        Json.parseToJsonElement(raw) as? JsonObject
    } catch (error: Exception) {
        null
    }
}

private fun wall(at: Long, zone: ZoneOffsets): Long = at + zone.at(at)

fun inSleep(config: SleepConfig, at: Long, zone: ZoneOffsets = ZoneOffsets.Device): Boolean {
    if (!config.enabled || config.lengthMin == 0) return false
    val minute = Math.floorMod(Math.floorDiv(wall(at, zone), MINUTE_MILLIS), DAY_MINUTES.toLong()).toInt()
    return Math.floorMod(minute - config.startMin, DAY_MINUTES) < config.lengthMin
}

fun nightEnd(config: SleepConfig, at: Long, zone: ZoneOffsets = ZoneOffsets.Device): Long {
    val offset = zone.at(at)
    val w = at + offset
    val dayStart = Math.floorDiv(w, DAY_MILLIS) * DAY_MILLIS
    var end = dayStart + config.endMin * MINUTE_MILLIS
    if (end <= w) end += DAY_MILLIS
    return end - offset
}

fun nightStart(config: SleepConfig, end: Long): Long = end - config.lengthMin * MINUTE_MILLIS

fun nightKey(end: Long, zone: ZoneOffsets = ZoneOffsets.Device): String =
    LocalDate.ofEpochDay(Math.floorDiv(wall(end, zone), DAY_MILLIS)).toString()

fun isQuietPush(config: SleepConfig, kind: String, at: Long, zone: ZoneOffsets = ZoneOffsets.Device): Boolean {
    if (!inSleep(config, at, zone)) return false
    if (kind in alwaysLoud) return false
    if (kind in sleepWaitingKinds && config.keepWaiting) return false
    if (kind == "error" && config.keepError) return false
    return true
}

data class NightTally(val key: String, val end: Long, val done: Int = 0, val error: Int = 0) {
    fun add(kind: String): NightTally = copy(done = if (kind == "done") done + 1 else done, error = if (kind == "error") error + 1 else error)

    fun encode(): String = buildJsonObject {
        put("k", JsonPrimitive(key))
        put("e", JsonPrimitive(end))
        put("d", JsonPrimitive(done))
        put("x", JsonPrimitive(error))
    }.toString()

    companion object {
        fun decode(raw: String?): NightTally? {
            val obj = parse(raw) ?: return null
            val key = (obj["k"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return null
            val end = (obj["e"] as? JsonPrimitive)?.takeIf { !it.isString }?.longOrNull ?: return null
            val done = (obj["d"] as? JsonPrimitive)?.takeIf { !it.isString }?.intOrNull ?: return null
            val error = (obj["x"] as? JsonPrimitive)?.takeIf { !it.isString }?.intOrNull ?: return null
            if (done < 0 || error < 0) return null
            return NightTally(key, end, done, error)
        }
    }
}

data class NightSummary(val done: Int = 0, val error: Int = 0, val waiting: Int = 0) {
    val isEmpty: Boolean get() = done == 0 && error == 0 && waiting == 0
}

data class WaitingCount(val count: Int, val at: Long)

fun summarizeNight(config: SleepConfig, end: Long, tally: NightTally?, waiting: Map<String, WaitingCount>): NightSummary {
    val start = nightStart(config, end)
    val waits = waiting.values.filter { it.at >= start && it.at < end }.sumOf { it.count }
    val same = tally != null && tally.end == end
    return NightSummary(if (same) tally!!.done else 0, if (same) tally!!.error else 0, waits)
}

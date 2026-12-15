package dev.ccm.orrery.remote.feature.viewers.domain.git

import dev.ccm.orrery.remote.feature.viewers.domain.ChangeEntry
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

const val LOG_PRELOAD_DISTANCE = 6
const val PUSH_PREVIEW_ROWS = 5
const val AGE_DAYS_LIMIT = 14

fun canCommit(staged: List<ChangeEntry>, message: String): Boolean = staged.isNotEmpty() && message.trim().isNotEmpty()

fun logQuery(skip: Int): JsonElement = buildJsonObject {
    put("branch", JsonNull)
    put("notRef", JsonNull)
    put("author", JsonNull)
    put("since", JsonNull)
    put("until", JsonNull)
    put("text", JsonNull)
    put("regex", false)
    put("matchCase", false)
    put("paths", JsonArray(emptyList()))
    put("skip", skip)
}

fun logPageFields(root: String, skip: Int): JsonObject = buildJsonObject {
    put("root", root)
    put("query", logQuery(skip))
}

fun pushFields(preview: PushPreview, root: String, ref: String): JsonObject = buildJsonObject {
    put("root", root)
    put("ref", ref)
    put("remote", preview.remote)
    put("branch", preview.branch)
    put("setUpstream", !preview.hasUpstream)
}

fun branchCreateFields(root: String, name: String, base: String?): JsonObject = buildJsonObject {
    put("root", root)
    put("name", name)
    put("base", base?.let { JsonPrimitive(it) } ?: JsonNull)
    put("checkout", false)
}

sealed interface Age {
    data object Now : Age

    data class Minutes(val n: Int) : Age

    data class Hours(val n: Int) : Age

    data class Days(val n: Int) : Age

    data class Date(val iso: String) : Age
}

fun ageOf(nowSeconds: Long, thenSeconds: Long, zone: java.time.ZoneId = java.time.ZoneId.systemDefault()): Age {
    val diff = nowSeconds - thenSeconds
    val days = diff / SECONDS_PER_DAY
    return when {
        days >= AGE_DAYS_LIMIT -> Age.Date(isoDate(thenSeconds, zone))
        days >= 1 -> Age.Days(days.toInt())
        diff >= SECONDS_PER_HOUR -> Age.Hours((diff / SECONDS_PER_HOUR).toInt())
        diff >= SECONDS_PER_MINUTE -> Age.Minutes((diff / SECONDS_PER_MINUTE).toInt())
        else -> Age.Now
    }
}

fun isoDate(seconds: Long, zone: java.time.ZoneId): String {
    val day = java.time.Instant.ofEpochSecond(seconds).atZone(zone).toLocalDate()
    return day.toString()
}

private const val SECONDS_PER_MINUTE = 60L
private const val SECONDS_PER_HOUR = 3_600L
private const val SECONDS_PER_DAY = 86_400L

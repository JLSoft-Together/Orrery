package dev.ccm.orrery.remote.feature.monitor.domain

import java.time.Instant
import java.time.ZoneId
import java.util.Locale

sealed interface Elapsed {
    data object LessThanMinute : Elapsed

    data class Minutes(val n: Int) : Elapsed

    data class Hours(val n: Int) : Elapsed

    data class Days(val n: Int) : Elapsed
}

fun shortElapsed(millis: Long): Elapsed {
    val seconds = millis / 1000
    if (millis < 0 || seconds < 60) return Elapsed.LessThanMinute
    val days = seconds / 86_400
    val hours = seconds / 3_600
    val minutes = seconds / 60
    return when {
        days >= 1 -> Elapsed.Days(days.toInt())
        hours >= 1 -> Elapsed.Hours(hours.toInt())
        else -> Elapsed.Minutes(minutes.toInt())
    }
}

fun compactCount(n: Long): String = when {
    n >= 1_000_000 -> String.format(Locale.ROOT, "%.1fM", n / 1_000_000.0)
    n >= 1_000 -> String.format(Locale.ROOT, "%.1fk", n / 1_000.0)
    else -> n.toString()
}

fun megabytes(bytes: Long): String = String.format(Locale.ROOT, "%.1f MB", bytes / (1 shl 20).toDouble())

fun clockText(millis: Long, zone: ZoneId = ZoneId.systemDefault()): String {
    val time = Instant.ofEpochMilli(millis).atZone(zone)
    return String.format(Locale.ROOT, "%02d:%02d", time.hour, time.minute)
}

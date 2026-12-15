package dev.ccm.orrery.remote.feature.chat.domain

enum class ElapsedUnit { LessThanMinute, Minutes, Hours, Days }

data class Elapsed(val unit: ElapsedUnit, val value: Int)

fun shortElapsed(millis: Long): Elapsed {
    val seconds = millis / 1000
    if (millis < 0 || seconds < 60) return Elapsed(ElapsedUnit.LessThanMinute, 0)
    val days = seconds / 86_400
    if (days >= 1) return Elapsed(ElapsedUnit.Days, days.toInt())
    val hours = seconds / 3_600
    if (hours >= 1) return Elapsed(ElapsedUnit.Hours, hours.toInt())
    return Elapsed(ElapsedUnit.Minutes, (seconds / 60).toInt())
}

fun msToNextMinute(nowMillis: Long): Long {
    val rest = 60_000L - (nowMillis % 60_000L)
    return if (rest <= 0L) 60_000L else rest
}

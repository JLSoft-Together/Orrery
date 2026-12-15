package dev.ccm.orrery.remote.feature.machinestate.domain

enum class StateElapsedUnit { LessThanMinute, Minutes, Hours, Days }

data class StateElapsed(val unit: StateElapsedUnit, val value: Int)

fun stateElapsed(millis: Long): StateElapsed {
    val seconds = millis / 1000
    if (millis < 0 || seconds < 60) return StateElapsed(StateElapsedUnit.LessThanMinute, 0)
    val days = seconds / 86_400
    if (days >= 1) return StateElapsed(StateElapsedUnit.Days, days.toInt())
    val hours = seconds / 3_600
    if (hours >= 1) return StateElapsed(StateElapsedUnit.Hours, hours.toInt())
    return StateElapsed(StateElapsedUnit.Minutes, (seconds / 60).toInt())
}

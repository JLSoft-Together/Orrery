package dev.ccm.orrery.remote.feature.queue.domain

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.commandMessage

sealed interface QueueQuestion {
    data class Plain(val text: String) : QueueQuestion

    data class Wait(val waitText: String?) : QueueQuestion
}

fun queueQuestion(pane: QueuePane): QueueQuestion {
    val menu = pane.menu
    if (menu != null && menu.question.isNotEmpty()) return QueueQuestion.Plain(menu.question)
    val question = pane.question
    if (!question.isNullOrEmpty()) return QueueQuestion.Plain(question)
    return QueueQuestion.Wait(pane.waitText ?: "question")
}

fun queueErrorMessage(error: CommandError, machineName: String?): UiText = when (error.code) {
    "notWaiting" -> UiText.Res(R.string.queue_err_not_waiting)
    "useMenu" -> UiText.Res(R.string.queue_err_use_menu)
    "stale" -> UiText.Res(R.string.push_menu_stale)
    else -> commandMessage(error, machineName)
}

enum class QueueElapsedUnit { LessThanMinute, Minutes, Hours, Days }

data class QueueElapsed(val unit: QueueElapsedUnit, val value: Int)

fun queueElapsed(millis: Long): QueueElapsed {
    val seconds = millis / 1000
    if (millis < 0 || seconds < 60) return QueueElapsed(QueueElapsedUnit.LessThanMinute, 0)
    val days = seconds / 86_400
    if (days >= 1) return QueueElapsed(QueueElapsedUnit.Days, days.toInt())
    val hours = seconds / 3_600
    if (hours >= 1) return QueueElapsed(QueueElapsedUnit.Hours, hours.toInt())
    return QueueElapsed(QueueElapsedUnit.Minutes, (seconds / 60).toInt())
}

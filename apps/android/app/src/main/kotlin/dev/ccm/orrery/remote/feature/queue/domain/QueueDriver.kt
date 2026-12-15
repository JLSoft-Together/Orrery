package dev.ccm.orrery.remote.feature.queue.domain

import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.actions.api.DangerAsk
import dev.ccm.orrery.remote.feature.actions.api.DangerController
import dev.ccm.orrery.remote.feature.actions.api.MenuAnswerer
import dev.ccm.orrery.remote.feature.actions.api.MenuOutcome
import dev.ccm.orrery.remote.remote.caps.QUEUE_SNOOZE_MINUTES
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.DangerRules
import dev.ccm.orrery.remote.remote.command.DangerVerdict
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.store.asNumber
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

data class QueueTimings(
    val snoozeUndoMillis: Long = 5_000L,
    val goneDelayMillis: Long = 1_500L,
    val sentLeaveMillis: Long = 450L,
    val replyTimeoutMillis: Long = 8_000L,
)

val QUEUE_DEFAULT_SNOOZE_MINUTES: Int = QUEUE_SNOOZE_MINUTES.first()

class QueueDriver(
    private val scope: CoroutineScope,
    val flow: QueueFlow,
    private val commands: MachineCommands,
    private val answerer: MenuAnswerer,
    private val danger: DangerController,
    private val rules: () -> DangerRules,
    private val toast: (UiText) -> Unit,
    private val machineName: () -> String?,
    private val allowed: () -> Boolean,
    private val notify: () -> Unit,
    private val timings: QueueTimings = QueueTimings(),
) {
    private val timers = HashMap<String, Job>()
    private val drafts = HashMap<String, String>()
    private val replying = HashSet<String>()

    fun draftOf(key: String): String = drafts[key].orEmpty()

    fun setDraft(key: String, text: String) {
        drafts[key] = text
        notify()
    }

    fun cancelTimers() {
        timers.values.forEach { it.cancel() }
        timers.clear()
    }

    private fun later(key: String, waitMillis: Long, run: () -> Unit) {
        timers.remove(key)?.cancel()
        timers[key] = scope.launch {
            delay(waitMillis)
            timers.remove(key)
            run()
        }
    }

    private fun retire(key: String) {
        flow.remove(key)
        drafts.remove(key)
        notify()
    }

    fun watchGone() {
        for (slot in flow.slots) {
            if (slot.phase == QueuePhase.Gone && slot.open && !timers.containsKey("gone-${slot.key}")) {
                later("gone-${slot.key}", timings.goneDelayMillis) { retire(slot.key) }
            }
        }
    }

    private fun sent(slot: QueueSlot) {
        flow.begin(slot.key, QueuePhase.Sent)
        notify()
        later("sent-${slot.key}", timings.sentLeaveMillis) { retire(slot.key) }
    }

    private fun fail(slot: QueueSlot, error: CommandError, uncertain: Boolean) {
        val code = error.code
        when {
            code == "notWaiting" || code == "notFound" -> flow.begin(slot.key, QueuePhase.Gone)
            code == "stale" || code == "useMenu" -> flow.begin(slot.key, QueuePhase.Stale)
            uncertain && (code == "timeout" || code == "offline") -> {
                flow.begin(slot.key, QueuePhase.Unsure)
                slot.unsureCode = code
            }
            else -> flow.resume(slot.key)
        }
        if (code != "stale") toast(queueErrorMessage(error, machineName()))
        watchGone()
        notify()
    }

    suspend fun pick(slot: QueueSlot, item: RemoteMenuItem) {
        val menu = slot.pane.menu
        if (menu == null || !slot.actionable || !allowed()) return
        slot.pickedLabel = item.label
        flow.begin(slot.key, QueuePhase.PendingUndo)
        notify()
        when (val outcome = answerer.answer(slot.key, menu, menu.sig, item.index)) {
            MenuOutcome.Sent -> {
                sent(slot)
                return
            }
            MenuOutcome.Stale -> flow.begin(slot.key, QueuePhase.Stale)
            MenuOutcome.Undone, MenuOutcome.Skipped -> flow.resume(slot.key)
            is MenuOutcome.Failed -> {
                val code = outcome.error.code
                if (code == "notFound" || code == "notWaiting") flow.begin(slot.key, QueuePhase.Gone) else flow.resume(slot.key)
            }
        }
        watchGone()
        notify()
    }

    suspend fun reply(slot: QueueSlot) {
        val value = draftOf(slot.key).trim()
        if (value.isEmpty() || !slot.canResend || !allowed()) return
        if (!replying.add(slot.key)) return
        try {
            sendReply(slot, value)
        } finally {
            replying.remove(slot.key)
        }
    }

    private suspend fun sendReply(slot: QueueSlot, value: String) {
        val verdict = danger.check(rules(), value)
        if (verdict == DangerVerdict.Cancelled) return
        var authed = verdict == DangerVerdict.Authed
        flow.begin(slot.key, QueuePhase.Sending)
        notify()
        for (attempt in 0 until 2) {
            when (val result = commands.run("ws.reply", replyFields(slot.key, value, authed), timings.replyTimeoutMillis)) {
                is CommandResult.Ok -> {
                    sent(slot)
                    return
                }
                is CommandResult.Failed -> {
                    val retry = attempt == 0 && result.error.code == "needsAuth"
                    if (retry && danger.prompt.ask(DangerAsk(value, rules().match(value) ?: "server"))) {
                        authed = true
                        continue
                    }
                    fail(slot, result.error, uncertain = true)
                    return
                }
            }
        }
    }

    suspend fun snooze(slot: QueueSlot, minutes: Int) {
        if (!slot.actionable || !allowed()) return
        flow.begin(slot.key, QueuePhase.Sending)
        notify()
        when (val result = commands.run("ws.snooze", snoozeFields(slot.key, minutes))) {
            is CommandResult.Ok -> {
                slot.snoozeMinutes = result.reply["minutes"].asNumber()?.toInt() ?: minutes
                flow.begin(slot.key, QueuePhase.Snoozed)
                notify()
                later("snooze-${slot.key}", timings.snoozeUndoMillis) { retire(slot.key) }
            }
            is CommandResult.Failed -> fail(slot, result.error, uncertain = false)
        }
    }

    suspend fun undoSnooze(slot: QueueSlot) {
        if (slot.phase != QueuePhase.Snoozed || !allowed()) return
        timers.remove("snooze-${slot.key}")?.cancel()
        flow.begin(slot.key, QueuePhase.Sending)
        notify()
        when (val result = commands.run("ws.snooze", snoozeFields(slot.key, null))) {
            is CommandResult.Ok -> {
                flow.resume(slot.key, afterUnsnooze = true)
                watchGone()
                notify()
            }
            is CommandResult.Failed -> {
                toast(queueErrorMessage(result.error, machineName()))
                retire(slot.key)
            }
        }
    }

    fun skip(slot: QueueSlot) {
        if (slot.phase != QueuePhase.Ready && slot.phase != QueuePhase.Stale) return
        flow.skip(slot.key)
        notify()
    }

    fun reload(slot: QueueSlot) {
        flow.refresh(slot.key)
        watchGone()
        notify()
    }
}

fun replyFields(paneKey: String, text: String, authed: Boolean): JsonObject = buildJsonObject {
    put("paneKey", JsonPrimitive(paneKey))
    put("text", JsonPrimitive(text))
    if (authed) put("authed", JsonPrimitive(true))
}

fun snoozeFields(paneKey: String, minutes: Int?): JsonObject = buildJsonObject {
    put("paneKey", JsonPrimitive(paneKey))
    put("minutes", if (minutes == null) JsonNull else JsonPrimitive(minutes))
}

package dev.ccm.orrery.remote.feature.actions.api

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.actions.domain.runStopAction
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.command.STOP_KEYS
import dev.ccm.orrery.remote.remote.command.commandMessage
import dev.ccm.orrery.remote.remote.command.sendKeys
import java.util.concurrent.atomic.AtomicBoolean

enum class StopOutcome { Sent, Cancelled, Offline, NotRunning, Failed }

data class StopResult(val outcome: StopOutcome, val error: CommandError? = null)

data class StopTarget(val paneKey: String, val title: String, val running: Boolean, val sinceMillis: Long?)

fun stopMessage(result: StopResult, machineName: String?): UiText? = when (result.outcome) {
    StopOutcome.Cancelled -> null
    StopOutcome.Offline -> UiText.Res(R.string.stop_offline)
    StopOutcome.NotRunning -> UiText.Res(R.string.stop_not_running)
    StopOutcome.Failed -> commandMessage(result.error ?: CommandError("internal", null, null), machineName)
    StopOutcome.Sent -> UiText.Res(R.string.chat_stopped)
}

class StopController(
    private val commands: MachineCommands,
    private val connected: () -> Boolean,
    private val machineName: () -> String?,
    private val toast: (UiText) -> Unit,
    private val onStopped: (StopTarget) -> Unit = {},
) {
    private val busy = AtomicBoolean(false)

    val prompt = PromptGate<StopTarget>()

    suspend fun stop(target: StopTarget?): StopResult? {
        if (!busy.compareAndSet(false, true)) return null
        try {
            val result = runStopAction(
                target = target,
                connected = connected,
                confirm = { prompt.ask(it) },
                send = { commands.sendKeys(it.paneKey, STOP_KEYS, it.sinceMillis) },
            )
            stopMessage(result, machineName())?.let(toast)
            if (result.outcome == StopOutcome.Sent && target != null) onStopped(target)
            return result
        } finally {
            busy.set(false)
        }
    }
}

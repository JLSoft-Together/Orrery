package dev.ccm.orrery.remote.feature.actions.domain

import dev.ccm.orrery.remote.feature.actions.api.StopOutcome
import dev.ccm.orrery.remote.feature.actions.api.StopResult
import dev.ccm.orrery.remote.feature.actions.api.StopTarget
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import kotlin.coroutines.cancellation.CancellationException

fun stoppable(target: StopTarget?): Boolean = target != null && target.running

suspend fun runStopAction(
    target: StopTarget?,
    connected: () -> Boolean,
    confirm: suspend (StopTarget) -> Boolean,
    send: suspend (StopTarget) -> CommandResult,
): StopResult {
    if (!connected()) return StopResult(StopOutcome.Offline)
    if (target == null || !stoppable(target)) return StopResult(StopOutcome.NotRunning)
    if (!confirm(target)) return StopResult(StopOutcome.Cancelled)
    if (!connected()) return StopResult(StopOutcome.Offline)
    val result = try {
        send(target)
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        return StopResult(StopOutcome.Failed, CommandError("internal", null, null))
    }
    return when (result) {
        is CommandResult.Ok -> StopResult(StopOutcome.Sent)
        is CommandResult.Failed -> StopResult(StopOutcome.Failed, result.error)
    }
}

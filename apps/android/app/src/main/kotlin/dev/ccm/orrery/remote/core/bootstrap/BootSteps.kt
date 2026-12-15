package dev.ccm.orrery.remote.core.bootstrap

import dev.ccm.orrery.remote.core.log.AppLog
import kotlin.coroutines.cancellation.CancellationException
import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.withTimeout

object BootCaps {
    val migration: Duration = 10.seconds
    val host: Duration = 10.seconds
    val lock: Duration = 5.seconds
    val push: Duration = 3.seconds
    val launch: Duration = 3.seconds
    val startHost: Duration = 60.seconds
}

class BootStep(
    val name: String,
    val cap: Duration,
    val required: Boolean = true,
    val run: suspend () -> Unit,
)

suspend fun runCapped(cap: Duration, onError: (Throwable) -> Unit = {}, step: suspend () -> Unit): Boolean =
    try {
        withTimeout(cap) { step() }
        true
    } catch (e: TimeoutCancellationException) {
        onError(e)
        false
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        onError(e)
        false
    }

suspend fun <T : Any> openWithRetry(
    tries: Int = 2,
    timeout: Duration = 2.seconds,
    gap: Duration = 300.milliseconds,
    pause: suspend (Duration) -> Unit = { delay(it) },
    onError: (Int, Throwable) -> Unit = { _, _ -> },
    open: suspend () -> T,
): T? {
    val total = tries.coerceAtLeast(1)
    for (attempt in 1..total) {
        try {
            return withTimeout(timeout) { open() }
        } catch (e: TimeoutCancellationException) {
            onError(attempt, e)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Throwable) {
            onError(attempt, e)
        }
        if (attempt < total) pause(gap)
    }
    return null
}

suspend fun runBootSteps(steps: List<BootStep>): String? {
    for (step in steps) {
        val ok = runCapped(step.cap, onError = { AppLog.w(BootErrorRouter.TAG, "step ${step.name} failed", it) }, step = step.run)
        if (!ok && step.required) return step.name
    }
    return null
}

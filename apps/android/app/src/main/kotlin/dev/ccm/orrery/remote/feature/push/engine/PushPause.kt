package dev.ccm.orrery.remote.feature.push.engine

import dev.ccm.orrery.remote.core.secret.SecureKv
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

const val PUSH_PAUSED_KEY = "push.pausedUntil"
const val PUSH_PAUSE_MILLIS = 60 * 60_000L

interface WaitingSink {
    suspend fun apply(count: Int, labels: List<String>, at: Long)

    suspend fun setPausedUntil(until: Long?)
}

object NoWaitingSink : WaitingSink {
    override suspend fun apply(count: Int, labels: List<String>, at: Long) = Unit

    override suspend fun setPausedUntil(until: Long?) = Unit
}

suspend fun readPausedUntil(kv: SecureKv, now: Long): Long? = try {
    kv.read(PUSH_PAUSED_KEY)?.toLongOrNull()?.takeIf { it > now }
} catch (error: CancellationException) {
    throw error
} catch (error: Exception) {
    null
}

class PushPause(
    private val kv: SecureKv,
    private val sink: WaitingSink,
    private val scope: CoroutineScope,
    private val now: () -> Long,
    private val onChange: suspend () -> Unit,
) {
    @Volatile
    var until: Long? = null
        private set
    private var timer: Job? = null

    val active: Boolean get() = until != null

    suspend fun load() {
        until = readPausedUntil(kv, now())
        if (until == null) kv.delete(PUSH_PAUSED_KEY) else schedule()
        sink.setPausedUntil(until)
    }

    suspend fun check(): Boolean {
        val u = until
        if (u != null && u <= now()) {
            end()
            onChange()
        }
        return until != null
    }

    suspend fun start() {
        val u = now() + PUSH_PAUSE_MILLIS
        until = u
        kv.write(PUSH_PAUSED_KEY, u.toString())
        schedule()
        sink.setPausedUntil(u)
        onChange()
    }

    suspend fun stop() {
        if (until == null) return
        end()
        onChange()
    }

    private suspend fun end() {
        until = null
        timer?.cancel()
        timer = null
        kv.delete(PUSH_PAUSED_KEY)
        sink.setPausedUntil(null)
    }

    private fun schedule() {
        timer?.cancel()
        val u = until ?: return
        timer = scope.launch {
            delay((u - now()).coerceAtLeast(0))
            check()
        }
    }
}

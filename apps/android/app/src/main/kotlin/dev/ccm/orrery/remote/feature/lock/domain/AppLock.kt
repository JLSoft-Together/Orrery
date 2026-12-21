package dev.ccm.orrery.remote.feature.lock.domain

import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

class AppLock(
    private val auth: DeviceAuth,
    private val kv: SecureKv,
    private val scope: CoroutineScope,
    private val wall: AppClock,
    private val mono: MonotonicClock,
) {
    private val mutable = MutableStateFlow(LockState())
    val state: StateFlow<LockState> = mutable.asStateFlow()

    private var running: Deferred<AuthOutcome>? = null
    private var expiry: Job? = null
    private var wallAt: Long? = null
    private var monoAt: Long? = null
    private var away = false
    private var foreground = true
    private var pausedWhileBusy = false

    val expired: Boolean
        get() {
            val s = mutable.value
            if (!s.enabled || s.locked || s.timeout == LockTimeout.EveryOpen) return false
            return elapsed() >= s.timeout.millis
        }

    suspend fun load() {
        val (enabled, timeout) = try {
            val on = resolveEnabled()
            on to LockTimeout.parse(kv.read(LOCK_TIMEOUT_KEY))
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            true to LockTimeout.Hour1
        }
        wallAt = null
        monoAt = null
        mutable.update { it.copy(enabled = enabled, timeout = timeout, loaded = true, locked = enabled) }
    }

    private suspend fun resolveEnabled(): Boolean {
        val stored = kv.read(LOCK_ENABLED_KEY)
        if (stored != null) return stored != "0"
        val on = !auth.isDeviceInsecure()
        try {
            kv.write(LOCK_ENABLED_KEY, if (on) "1" else "0")
            kv.write(LOCK_DEFAULT_VERSION_KEY, LOCK_DEFAULT_VERSION)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            Unit
        }
        return on
    }

    private fun ask(): Deferred<AuthOutcome> {
        running?.let { return it }
        val job = scope.async(start = CoroutineStart.LAZY) {
            val outcome = try {
                auth.authenticate()
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                AuthOutcome.Failed
            }
            running = null
            mutable.update { it.copy(busy = false, last = outcome) }
            val paused = pausedWhileBusy
            pausedWhileBusy = false
            if (paused && (mutable.value.timeout == LockTimeout.EveryOpen || !foreground)) lock()
            outcome
        }
        running = job
        mutable.update { it.copy(busy = true) }
        job.start()
        return job
    }

    suspend fun unlock(): AuthOutcome {
        if (!mutable.value.enabled) {
            if (mutable.value.locked) open()
            return AuthOutcome.Success
        }
        val outcome = ask().await()
        val s = mutable.value
        if (outcome == AuthOutcome.Success && s.enabled && s.locked) open()
        return outcome
    }

    suspend fun confirm(): AuthOutcome = ask().await()

    private fun stamp() {
        wallAt = wall.nowMillis()
        monoAt = mono.elapsedMillis()
    }

    private fun open() {
        stamp()
        mutable.update { it.copy(locked = false) }
        arm()
    }

    fun lock() {
        if (!mutable.value.enabled) return
        expiry?.cancel()
        expiry = null
        wallAt = null
        monoAt = null
        mutable.update { it.copy(locked = true) }
    }

    fun lockIfExpired() {
        if (expired) lock()
    }

    private fun elapsed(): Long {
        val w = wallAt ?: return 0L
        val m = monoAt ?: return 0L
        return maxOf(wall.nowMillis() - w, mono.elapsedMillis() - m)
    }

    private fun arm() {
        expiry?.cancel()
        expiry = null
        val s = mutable.value
        if (!s.enabled || s.locked || s.timeout == LockTimeout.EveryOpen) return
        val remaining = (s.timeout.millis - elapsed()).coerceAtLeast(0L)
        expiry = scope.launch {
            delay(remaining)
            expiry = null
            if (expired) lock() else arm()
        }
    }

    fun appPaused() {
        foreground = false
        away = true
        if (running != null) {
            pausedWhileBusy = true
            return
        }
        if (mutable.value.timeout == LockTimeout.EveryOpen) lock()
    }

    fun appResumed() {
        foreground = true
        if (!mutable.value.enabled || running != null) return
        val wasAway = away
        away = false
        if (!mutable.value.locked && expired) lock()
        if (mutable.value.locked) {
            if (wasAway) scope.launch { unlock() }
        } else {
            arm()
        }
    }

    suspend fun turnOffWithoutAuth(): Boolean {
        if (!auth.isDeviceInsecure()) return false
        return apply(enabled = false)
    }

    suspend fun isDeviceInsecure(): Boolean = auth.isDeviceInsecure()

    suspend fun apply(enabled: Boolean? = null, timeout: LockTimeout? = null): Boolean {
        val s = mutable.value
        val nextEnabled = enabled ?: s.enabled
        val nextTimeout = timeout ?: s.timeout
        try {
            kv.write(LOCK_ENABLED_KEY, if (nextEnabled) "1" else "0")
            kv.write(LOCK_TIMEOUT_KEY, nextTimeout.key)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            return false
        }
        if (!nextEnabled) {
            expiry?.cancel()
            expiry = null
            mutable.update { it.copy(enabled = false, timeout = nextTimeout, locked = false) }
        } else {
            mutable.update { it.copy(enabled = true, timeout = nextTimeout) }
            if (!mutable.value.locked) {
                stamp()
                arm()
            }
        }
        return true
    }
}

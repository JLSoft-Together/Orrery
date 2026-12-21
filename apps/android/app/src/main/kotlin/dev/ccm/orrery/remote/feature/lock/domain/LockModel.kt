package dev.ccm.orrery.remote.feature.lock.domain

import dev.ccm.orrery.remote.remote.command.AuthOutcome

const val LOCK_ENABLED_KEY = "applock.enabled"
const val LOCK_TIMEOUT_KEY = "applock.timeout"
const val LOCK_DEFAULT_VERSION_KEY = "applock.default.v"
const val LOCK_DEFAULT_VERSION = "2"

enum class LockTimeout(val key: String, val millis: Long) {
    EveryOpen("everyOpen", 0L),
    Minutes15("minutes15", 15 * 60_000L),
    Hour1("hour1", 60 * 60_000L),
    Hours4("hours4", 4 * 60 * 60_000L),
    ;

    companion object {
        fun parse(raw: String?): LockTimeout = entries.firstOrNull { it.key == raw } ?: Hour1
    }
}

data class LockState(
    val enabled: Boolean = true,
    val timeout: LockTimeout = LockTimeout.Hour1,
    val locked: Boolean = true,
    val loaded: Boolean = false,
    val busy: Boolean = false,
    val last: AuthOutcome? = null,
) {
    val shut: Boolean get() = enabled && (locked || !loaded)

    val hostLocked: Boolean get() = enabled && locked
}

interface DeviceAuth {
    suspend fun authenticate(): AuthOutcome

    suspend fun isDeviceInsecure(): Boolean
}

fun interface MonotonicClock {
    fun elapsedMillis(): Long
}

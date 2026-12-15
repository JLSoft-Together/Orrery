package dev.ccm.orrery.remote.feature.notify.domain

const val WAITING_STALE_MS = 30L * 60L * 1000L
const val WAITING_LABEL_MAX = 24
const val WAITING_LABEL_COUNT = 2
const val WAITING_COUNT_MAX = 999

data class WaitingState(val count: Int = -1, val labels: List<String> = emptyList(), val at: Long = 0L, val pausedUntil: Long = 0L) {
    fun hasData(): Boolean = count >= 0 && at > 0

    fun isFresh(now: Long): Boolean = hasData() && at <= now && now - at <= WAITING_STALE_MS

    fun isPaused(now: Long): Boolean = pausedUntil > now
}

enum class WaitingView { Paused, Fresh, Stale }

data class WaitingDisplay(val view: WaitingView, val count: Int, val labels: List<String>, val active: Boolean, val paused: Boolean)

fun cutLabel(text: String): String {
    val trimmed = text.trim()
    if (trimmed.codePointCount(0, trimmed.length) <= WAITING_LABEL_MAX) return trimmed
    return trimmed.substring(0, trimmed.offsetByCodePoints(0, WAITING_LABEL_MAX))
}

fun applyWaiting(current: WaitingState, count: Int, labels: List<String>, at: Long): WaitingState? {
    if (current.at > at) return null
    val clean = if (count > 0) labels.map(::cutLabel).filter { it.isNotEmpty() }.take(WAITING_LABEL_COUNT) else emptyList()
    return current.copy(count = count.coerceIn(0, WAITING_COUNT_MAX), labels = clean, at = at)
}

fun displayOf(state: WaitingState, now: Long): WaitingDisplay {
    val paused = state.isPaused(now)
    val fresh = state.isFresh(now)
    val view = when {
        paused -> WaitingView.Paused
        fresh -> WaitingView.Fresh
        else -> WaitingView.Stale
    }
    return WaitingDisplay(view, state.count, state.labels, active = !paused && fresh && state.count > 0, paused = paused)
}

fun nextRefresh(state: WaitingState, now: Long): Long? {
    val times = mutableListOf<Long>()
    if (state.hasData() && state.at <= now) times += state.at + WAITING_STALE_MS + 1000L
    if (state.isPaused(now)) times += state.pausedUntil + 1000L
    return times.filter { it > now }.minOrNull()
}

package dev.ccm.orrery.remote.feature.notify.api

interface NotifyEntry {
    fun applyWaiting(count: Int, labels: List<String>, at: Long)

    fun setPausedUntil(until: Long?)

    fun refresh()
}

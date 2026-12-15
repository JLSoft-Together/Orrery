package dev.ccm.orrery.remote.feature.notify.di

import android.content.Context
import dev.ccm.orrery.remote.feature.notify.api.NotifyEntry
import dev.ccm.orrery.remote.feature.notify.data.WaitingStore

class NotifyModule(private val context: Context) : NotifyEntry {
    override fun applyWaiting(count: Int, labels: List<String>, at: Long) = WaitingStore.apply(context, count, labels, at)

    override fun setPausedUntil(until: Long?) = WaitingStore.setPausedUntil(context, until ?: 0L)

    override fun refresh() = WaitingStore.refresh(context)
}

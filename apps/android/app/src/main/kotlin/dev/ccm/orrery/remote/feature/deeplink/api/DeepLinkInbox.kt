package dev.ccm.orrery.remote.feature.deeplink.api

import dev.ccm.orrery.remote.feature.deeplink.domain.DeepLink
import dev.ccm.orrery.remote.feature.deeplink.domain.LinkDedupe
import dev.ccm.orrery.remote.feature.deeplink.domain.parseDeepLink
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

data class PendingLink(val link: DeepLink, val token: Long)

class DeepLinkInbox(nowMillis: () -> Long, private val lockIfExpired: () -> Unit = {}) {
    private val dedupe = LinkDedupe(nowMillis)
    private val state = MutableStateFlow<PendingLink?>(null)
    private var counter = 0L

    val pending: StateFlow<PendingLink?> = state.asStateFlow()

    fun offerRaw(raw: String): Boolean {
        val link = parseDeepLink(raw) ?: return false
        return offer(link)
    }

    @Synchronized
    fun offer(link: DeepLink): Boolean {
        if (!dedupe.accept(link)) return false
        lockIfExpired()
        counter += 1
        state.value = PendingLink(link, counter)
        return true
    }

    fun consume(item: PendingLink) {
        state.compareAndSet(item, null)
    }
}

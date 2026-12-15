package dev.ccm.orrery.remote.feature.share.api

import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.feature.share.domain.ShareParse
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicLong
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.serialization.Serializable

@Serializable
data class ShareRoute(val token: Long) : NavKey

class ShareInbox {
    private val counter = AtomicLong()
    private val held = ConcurrentHashMap<Long, ShareParse>()
    private val state = MutableStateFlow<ShareRoute?>(null)

    val pending: StateFlow<ShareRoute?> = state.asStateFlow()

    fun offer(parse: ShareParse) {
        val token = counter.incrementAndGet()
        held[token] = parse
        state.value = ShareRoute(token)
    }

    fun consume(route: ShareRoute) {
        state.compareAndSet(route, null)
    }

    fun parseOf(token: Long): ShareParse? = held[token]

    fun release(token: Long) {
        held.remove(token)
    }
}

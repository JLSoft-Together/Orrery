package dev.ccm.orrery.remote.feature.needsyou.di

import android.content.Context
import dev.ccm.orrery.remote.feature.inbox.api.InboxEntry
import dev.ccm.orrery.remote.feature.needsyou.api.NeedsYouEntry
import dev.ccm.orrery.remote.feature.needsyou.data.HostNeedsSource
import dev.ccm.orrery.remote.feature.needsyou.data.LauncherBadge
import dev.ccm.orrery.remote.feature.needsyou.data.NeedsSource
import dev.ccm.orrery.remote.feature.needsyou.domain.liveNeedsCount
import dev.ccm.orrery.remote.remote.host.RemoteHost
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

class NeedsYouModule(
    host: RemoteHost,
    context: Context,
    private val inbox: InboxEntry,
    private val scope: CoroutineScope,
    val pushed: suspend (Long) -> Map<String, Pair<Int, Long>>,
) : NeedsYouEntry {
    val source: NeedsSource = HostNeedsSource(host)
    val inboxEntry: InboxEntry get() = inbox
    private val badge = LauncherBadge(context.applicationContext)

    override fun setBadge(count: Int) = badge.set(count)

    override fun start() {
        scope.launch { inbox.needs().map(::liveNeedsCount).distinctUntilChanged().collect { badge.set(it) } }
    }
}

package dev.ccm.orrery.remote.feature.viewers.di

import dev.ccm.orrery.remote.feature.viewers.data.RemoteViewerSource
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.remote.host.RemoteHost
import kotlinx.coroutines.CoroutineScope

class ViewersModule(host: RemoteHost, scope: CoroutineScope) {
    val source: ViewerSource = RemoteViewerSource(host, scope)
}

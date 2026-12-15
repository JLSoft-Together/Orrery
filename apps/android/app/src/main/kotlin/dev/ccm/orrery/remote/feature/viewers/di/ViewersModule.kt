package dev.ccm.orrery.remote.feature.viewers.di

import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.viewers.data.RemoteViewerSource
import dev.ccm.orrery.remote.feature.viewers.data.ReviewBoards
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.remote.host.RemoteHost
import kotlinx.coroutines.CoroutineScope

class ViewersModule(host: RemoteHost, scope: CoroutineScope, secureKv: SecureKv, val drafts: ChatDrafts) {
    val source: ViewerSource = RemoteViewerSource(host, scope)
    val reviews = ReviewBoards(secureKv, scope)
}

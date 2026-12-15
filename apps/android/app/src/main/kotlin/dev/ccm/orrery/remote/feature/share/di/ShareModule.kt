package dev.ccm.orrery.remote.feature.share.di

import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.feature.media.api.MediaUpload
import dev.ccm.orrery.remote.feature.share.api.ShareInbox
import dev.ccm.orrery.remote.feature.share.data.RemoteShareSource
import dev.ccm.orrery.remote.feature.share.data.ShareSource
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import kotlinx.coroutines.CoroutineScope

class ShareModule(host: RemoteHost, machines: MachineRepository, scope: CoroutineScope, val upload: MediaUpload, val drafts: ChatDrafts) {
    val inbox = ShareInbox()
    val source: ShareSource = RemoteShareSource(host, machines, scope)
}

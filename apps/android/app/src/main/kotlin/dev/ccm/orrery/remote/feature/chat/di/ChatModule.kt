package dev.ccm.orrery.remote.feature.chat.di

import dev.ccm.orrery.remote.feature.chat.data.ChatLogCache
import dev.ccm.orrery.remote.feature.chat.data.ChatSource
import dev.ccm.orrery.remote.feature.chat.data.RemoteChatSource
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import kotlinx.coroutines.CoroutineScope

class ChatModule(host: RemoteHost, machines: MachineRepository, val detached: CoroutineScope) {
    val source: ChatSource = RemoteChatSource(host, machines)
    val cache: ChatLogCache = ChatLogCache()
}

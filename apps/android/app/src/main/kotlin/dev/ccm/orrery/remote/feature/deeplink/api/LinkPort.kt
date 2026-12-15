package dev.ccm.orrery.remote.feature.deeplink.api

import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.feature.actions.api.MenuAnswerer
import dev.ccm.orrery.remote.feature.actions.api.StopController
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow

data class LinkFeed(val machineName: String, val link: LinkState, val view: MachineView)

interface LinkPort {
    fun known(machineId: String): Boolean

    suspend fun select(machineId: String)

    fun feed(machineId: String): Flow<LinkFeed>

    fun commands(machineId: String): MachineCommands

    fun stopped(machineId: String, paneKey: String)
}

interface LinkNav {
    fun reset(keys: List<NavKey>)

    fun go(key: NavKey)
}

class LinkActiveActions(val answerer: MenuAnswerer, val stopper: StopController)

class LinkSurface {
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 8)
    private val activeFlow = MutableStateFlow<LinkActiveActions?>(null)

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()
    val active: StateFlow<LinkActiveActions?> = activeFlow.asStateFlow()

    fun toast(message: ToastMessage) {
        toastFlow.tryEmit(message)
    }

    fun publish(actions: LinkActiveActions?) {
        activeFlow.value = actions
    }
}

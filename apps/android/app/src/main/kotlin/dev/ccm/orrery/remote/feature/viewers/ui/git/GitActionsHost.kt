package dev.ccm.orrery.remote.feature.viewers.ui.git

import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.ui.ViewerActions
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn

class GitActionsHost(source: ViewerSource, machineId: String, scope: CoroutineScope) {
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = TOAST_BUFFER)
    private val view = source.view(machineId)

    val role: StateFlow<DeviceRole> = view.map { it.role }.stateIn(scope, SharingStarted.Eagerly, DeviceRole.View)

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    val actions = ViewerActions(
        api = source.api(machineId),
        confirmCount = view.map { it.confirms.size },
        scope = scope,
        toast = ::toast,
        role = { role.value },
    )

    fun toast(text: UiText) {
        toastFlow.tryEmit(ToastMessage(text))
    }

    private companion object {
        const val TOAST_BUFFER = 8
    }
}

package dev.ccm.orrery.remote.remote.command

import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject

data class ToastMessage(val text: UiText, val retry: (() -> Unit)? = null)

class CommandRunner(
    private val scope: CoroutineScope,
    private val commands: MachineCommands,
    private val machineName: () -> String?,
    private val role: () -> DeviceRole,
) {
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = BUFFER)

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    val link
        get() = commands.link

    fun requireFull(): Boolean = require(RoleNeed.Full)

    fun requireChat(): Boolean = require(RoleNeed.Chat)

    fun require(need: RoleNeed): Boolean {
        if (roleAllows(role(), need)) return true
        toastFlow.tryEmit(ToastMessage(roleNeedMessage(need)))
        return false
    }

    suspend fun run(
        type: String,
        fields: JsonObject? = null,
        success: UiText? = null,
        timeoutMillis: Long? = null,
    ): JsonObject? = when (val result = commands.run(type, fields, timeoutMillis)) {
        is CommandResult.Ok -> {
            if (success != null) toastFlow.tryEmit(ToastMessage(success))
            result.reply
        }
        is CommandResult.Failed -> {
            val name = machineName()
            val retry = if (name != null && result.error.retryable) ({ launch(type, fields, success, timeoutMillis) }) else null
            toastFlow.tryEmit(ToastMessage(commandMessage(result.error, name), retry))
            null
        }
    }

    fun launch(
        type: String,
        fields: JsonObject? = null,
        success: UiText? = null,
        timeoutMillis: Long? = null,
        onDone: (JsonObject?) -> Unit = {},
    ) {
        scope.launch { onDone(run(type, fields, success, timeoutMillis)) }
    }

    fun toast(text: UiText) {
        toastFlow.tryEmit(ToastMessage(text))
    }

    private companion object {
        const val BUFFER = 8
    }
}

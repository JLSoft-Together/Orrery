package dev.ccm.orrery.remote.feature.viewers.ui.run

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.SLOW_COMMAND_MILLIS
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerReply
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunBoard
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunConfigInfo
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunDeviceInfo
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunSessionInfo
import dev.ccm.orrery.remote.feature.viewers.domain.str
import dev.ccm.orrery.remote.feature.viewers.domain.strFields
import dev.ccm.orrery.remote.feature.viewers.ui.ViewerActions
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

data class RunUi(
    val configs: List<RunConfigInfo> = emptyList(),
    val devices: List<RunDeviceInfo> = emptyList(),
    val board: RunBoard = RunBoard(),
    val configId: String? = null,
    val deviceId: String? = null,
    val loading: Boolean = true,
    val error: Throwable? = null,
    val starting: Boolean = false,
    val role: DeviceRole = DeviceRole.Full,
) {
    val full: Boolean
        get() = role.canFull

    val config: RunConfigInfo?
        get() = configs.firstOrNull { it.id == configId }

    val device: RunDeviceInfo?
        get() = devices.firstOrNull { it.id == deviceId }
}

class RunViewModel(
    val machineId: String,
    val root: String,
    source: ViewerSource,
) : ViewModel() {
    private val api = source.api(machineId)
    private val state = MutableStateFlow(RunUi())
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 8)
    private val actions = ViewerActions(api, emptyFlow(), viewModelScope, { toastFlow.tryEmit(ToastMessage(it)) }, { state.value.role })

    val ui: StateFlow<RunUi> = state.asStateFlow()

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    init {
        api.events.onEach { event -> state.update { it.copy(board = it.board.onEvent(event, root)) } }.launchIn(viewModelScope)
        source.view(machineId).map { it.role }.onEach { role -> state.update { it.copy(role = role) } }.launchIn(viewModelScope)
        load()
    }

    fun load() {
        viewModelScope.launch {
            state.update { it.copy(loading = true) }
            try {
                val configs = RunConfigInfo.parseAll(api.call("run.configs", strFields("root" to root)).data())
                val devices = RunDeviceInfo.parseAll(api.call("run.devices").data())
                val sessions = RunSessionInfo.parseAll(api.call("run.sessions").data())
                state.update {
                    it.copy(
                        configs = configs,
                        devices = devices,
                        board = it.board.withSessions(sessions, root),
                        configId = it.configId ?: configs.firstOrNull()?.id,
                        deviceId = it.deviceId ?: devices.firstOrNull { d -> d.ready }?.id,
                        error = null,
                        loading = false,
                    )
                }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                state.update { it.copy(error = error, loading = false) }
            }
        }
    }

    fun pickConfig(id: String) = state.update { it.copy(configId = id) }

    fun pickDevice(id: String) {
        if (state.value.devices.any { it.id == id && it.ready }) state.update { it.copy(deviceId = id) }
    }

    fun start() {
        val current = state.value
        val configId = current.configId ?: return
        if (current.starting) return
        state.update { it.copy(starting = true) }
        viewModelScope.launch {
            val fields = buildJsonObject {
                put("root", root)
                put("configId", configId)
                put("deviceId", current.deviceId)
            }
            val reply = actions.run("run.start", fields, SLOW_COMMAND_MILLIS, need = RoleNeed.Full)
            state.update { it.copy(starting = false) }
            val sessionId = (reply as? ViewerReply.Done)?.map?.get("sessionId").str()
            if (sessionId != null && sessionId !in state.value.board.sessions) load()
        }
    }

    fun stop(session: RunSessionInfo) {
        viewModelScope.launch { actions.run("run.stop", strFields("sessionId" to session.id), need = RoleNeed.Full) }
    }

    fun reload(session: RunSessionInfo, hot: Boolean) {
        val fields = JsonObject(mapOf("sessionId" to JsonPrimitive(session.id), "hot" to JsonPrimitive(hot)))
        viewModelScope.launch { actions.run("run.reload", fields, need = RoleNeed.Full) }
    }

    private fun ViewerReply.data() = (this as? ViewerReply.Done)?.data
}

package dev.ccm.orrery.remote.feature.testdev.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.testdev.api.ActionAuth
import dev.ccm.orrery.remote.feature.testdev.data.TestDevSource
import dev.ccm.orrery.remote.feature.testdev.domain.ACT_WAIT_MILLIS
import dev.ccm.orrery.remote.feature.testdev.domain.SHOT_WAIT_MILLIS
import dev.ccm.orrery.remote.feature.testdev.domain.TestAction
import dev.ccm.orrery.remote.feature.testdev.domain.TestApp
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevFailure
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevReply
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevView
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevice
import dev.ccm.orrery.remote.feature.testdev.domain.TestError
import dev.ccm.orrery.remote.feature.testdev.domain.TestShot
import dev.ccm.orrery.remote.feature.testdev.domain.actionEnabled
import dev.ccm.orrery.remote.feature.testdev.domain.actionFields
import dev.ccm.orrery.remote.feature.testdev.domain.testErrorOf
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.command.errorMessage
import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.role.isRoleDenied
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

data class TestDevUi(
    val view: TestDevView? = null,
    val error: Throwable? = null,
    val loading: Boolean = true,
    val session: String? = null,
    val shots: Map<String, TestShot> = emptyMap(),
    val busy: Set<String> = emptySet(),
    val role: DeviceRole = DeviceRole.Full,
) {
    val app: TestApp?
        get() = view?.appFor(session)

    val full: Boolean
        get() = view?.full == true && role.canFull
}

fun testDevErrorText(error: Throwable): UiText {
    if (error !is TestDevFailure) return errorMessage("internal")
    val res = when (testErrorOf(error.code)) {
        TestError.NotConnected -> R.string.qd_err_not_connected
        TestError.NoApk -> R.string.qd_err_no_apk
        TestError.NoLauncher -> R.string.qd_err_no_launcher
        TestError.Launch -> R.string.qd_err_launch
        TestError.Secure -> R.string.qd_err_secure
        TestError.Capture -> R.string.qd_err_capture
        TestError.Signature -> R.string.qd_err_signature
        TestError.Storage -> R.string.qd_err_storage
        TestError.Downgrade -> R.string.qd_err_downgrade
        TestError.Unauthorized -> R.string.qd_err_unauthorized
        TestError.Adb -> R.string.qd_err_adb
        TestError.Other -> null
    }
    if (res != null) return UiText.Res(res)
    return when (error.code) {
        "denied", "timeout", "busy" -> errorMessage(error.code, isRoleDenied(error.detail))
        else -> UiText.Res(R.string.qd_err_action, listOf(error.code))
    }
}

class TestDevViewModel(
    val machineId: String,
    private val source: TestDevSource,
    private val auth: ActionAuth,
    private val now: () -> Long = System::currentTimeMillis,
) : ViewModel() {
    private val state = MutableStateFlow(TestDevUi())
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 8)

    val ui: StateFlow<TestDevUi> = state.asStateFlow()

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    init {
        source.events(machineId).onEach { event -> if (isReloadEvent(event)) load() }.launchIn(viewModelScope)
        source.view(machineId).map { it.role }.onEach { role -> state.update { it.copy(role = role) } }.launchIn(viewModelScope)
        load()
    }

    private fun isReloadEvent(event: JsonObject): Boolean {
        val type = (event["t"] as? JsonPrimitive)?.content
        return type == "device.role" || type == "hello"
    }

    fun load() {
        viewModelScope.launch {
            state.update { it.copy(loading = true) }
            try {
                val reply = source.call(machineId, "qa.devices")
                val view = TestDevView.parse((reply as? TestDevReply.Done)?.data)
                state.update { it.copy(view = view, session = view.appFor(it.session)?.session, error = null, loading = false) }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                state.update { it.copy(error = error, loading = false) }
            }
        }
    }

    fun pickApp(session: String) = state.update { it.copy(session = session) }

    fun run(action: TestAction, device: TestDevice) {
        val current = state.value
        val app = current.app
        if (!actionEnabled(action, current.full, device, app, device.id in current.busy)) return
        state.update { it.copy(busy = it.busy + device.id) }
        viewModelScope.launch {
            try {
                if (action.dangerous && !auth.authorize()) {
                    toast(UiText.Res(R.string.qd_auth_failed))
                    return@launch
                }
                val shot = action == TestAction.Shot
                val reply = source.call(machineId, if (shot) "qa.shot" else "qa.act", actionFields(action, device, app), if (shot) SHOT_WAIT_MILLIS else ACT_WAIT_MILLIS)
                when (reply) {
                    TestDevReply.Cancelled -> toast(UiText.Res(R.string.v_cancelled))
                    TestDevReply.Pending -> toast(UiText.Res(R.string.v_wait_confirm))
                    is TestDevReply.Done -> onDone(action, device, reply)
                }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                toast(testDevErrorText(error))
            } finally {
                state.update { it.copy(busy = it.busy - device.id) }
            }
        }
    }

    private fun onDone(action: TestAction, device: TestDevice, reply: TestDevReply.Done) {
        if (action != TestAction.Shot) {
            toast(UiText.Res(if (action == TestAction.Launch) R.string.qd_opened else R.string.qd_done))
            return
        }
        val parsed = TestShot.parse(reply.data, now())
        if (parsed == null) toast(UiText.Res(R.string.qd_err_capture)) else state.update { it.copy(shots = it.shots + (device.id to parsed)) }
    }

    private fun toast(text: UiText) {
        toastFlow.tryEmit(ToastMessage(text))
    }
}

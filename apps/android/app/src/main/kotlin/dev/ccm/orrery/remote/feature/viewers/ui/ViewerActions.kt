package dev.ccm.orrery.remote.feature.viewers.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.data.ViewerApi
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerReply
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.command.roleAllows
import dev.ccm.orrery.remote.remote.command.roleNeedMessage
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject

const val RELOAD_AFTER_CONFIRM_MILLIS = 800L

class ViewerActions(
    private val api: ViewerApi,
    private val confirmCount: Flow<Int>,
    private val scope: CoroutineScope,
    private val toast: (UiText) -> Unit,
    private val role: () -> DeviceRole = { DeviceRole.Full },
    private val reloadDelayMillis: Long = RELOAD_AFTER_CONFIRM_MILLIS,
) {
    fun allowed(need: RoleNeed): Boolean {
        if (roleAllows(role(), need)) return true
        toast(roleNeedMessage(need))
        return false
    }

    suspend fun run(
        type: String,
        fields: JsonObject? = null,
        timeoutMillis: Long? = null,
        success: UiText? = null,
        need: RoleNeed? = null,
        after: (() -> Unit)? = null,
    ): ViewerReply? {
        if (need != null && !allowed(need)) return null
        return try {
            val reply = api.call(type, fields, timeoutMillis)
            when (reply) {
                ViewerReply.Cancelled -> toast(UiText.Res(R.string.v_cancelled))
                ViewerReply.Pending -> {
                    toast(UiText.Res(R.string.v_wait_confirm))
                    if (after != null) reloadAfterConfirm(after)
                }
                is ViewerReply.Done -> {
                    if (success != null) toast(success)
                    after?.invoke()
                }
            }
            reply
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            toast(viewerErrorText(error))
            null
        }
    }

    private fun reloadAfterConfirm(reload: () -> Unit) {
        scope.launch {
            confirmCount.distinctUntilChanged().drop(1).first { it == 0 }
            delay(reloadDelayMillis)
            reload()
        }
    }
}

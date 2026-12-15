package dev.ccm.orrery.remote.feature.push.domain

import java.net.URLEncoder
import kotlinx.coroutines.flow.Flow
import kotlinx.serialization.json.JsonObject

const val PUSH_ENABLED_KEY = "push.enabled"
const val PUSH_CONFIGS_KEY = "push.configs"
const val PUSH_PENDING_KEY = "push.unregister"
const val PUSH_MUTE_KEY = "push.mute"
const val PUSH_WAITING_KEY = "push.waiting.v1"
const val APP_LINK_SCHEME = "orrery-remote"
val pushGroups = listOf("waiting", "done", "error")

enum class PushResult { On, Off, Denied, Unavailable }

enum class PushPermission { Granted, Denied }

class PushException(val code: String) : Exception(code)

data class PushTokenChange(val projectId: String, val token: String)

interface PushSession {
    val machineId: String

    suspend fun send(type: String, fields: JsonObject)
}

data class PushConfigUpdate(val machineId: String, val config: PushConfig?)

interface PushHost {
    val readySessions: Flow<PushSession>

    fun readyNow(): List<PushSession>

    val configs: Flow<PushConfigUpdate>
}

interface PushGateway {
    val activeProject: String?

    suspend fun open(config: PushConfig): Boolean

    suspend fun permission(): PushPermission

    suspend fun requestPermission(): PushPermission

    suspend fun token(): String?

    suspend fun deleteToken()

    val tokenRefresh: Flow<PushTokenChange>

    val sealing: Boolean
}

interface PushNotifier {
    suspend fun ready(): Boolean

    suspend fun show(notice: PushNotice)

    suspend fun clearMachine(machine: String)
}

data class PushState(
    val enabled: Boolean = false,
    val configured: Boolean = false,
    val usable: Boolean = false,
    val foreign: Int = 0,
    val revoked: Boolean = false,
    val error: String? = null,
    val muted: Set<String> = setOf("error"),
    val content: Boolean = true,
    val pausedUntil: Long? = null,
)

private fun enc(s: String): String = URLEncoder.encode(s, "UTF-8")

fun pushLink(data: Map<String, String>): String? {
    if (data["k"] == "sleep") return "$APP_LINK_SCHEME://sleep"
    val machine = data["m"] ?: return null
    if (!pushMachinePattern.matches(machine)) return null
    if (data["k"] == "crash") return "$APP_LINK_SCHEME://m/$machine/testdev"
    val pane = data["p"] ?: return "$APP_LINK_SCHEME://m/$machine"
    if (!pushPanePattern.matches(pane)) return null
    val sig = data["sig"]
    val index = data["i"]?.toIntOrNull()
    val menu = data["a"] == "menu" && sig != null && pushSigPattern.matches(sig) && index != null && index in 1..99
    val base = "$APP_LINK_SCHEME://m/$machine/p/${enc(pane)}"
    return when {
        menu -> "$base?menu=${enc(sig!!)}&i=$index"
        data["a"] == STOP_ACTION_ID -> "$base?stop=1"
        else -> base
    }
}

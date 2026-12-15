package dev.ccm.orrery.remote.feature.clip.domain

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

const val MAX_CLIP_BYTES = 64 * 1024
const val CLIP_CAP = "clip"

enum class ClipPushResult { Sent, Empty, TooLarge, Secret, Denied, Role, Offline, Failed }

fun clipEventText(event: JsonObject): String? {
    if ((event["t"] as? JsonPrimitive)?.takeIf { it.isString }?.content != "clip") return null
    val text = (event["text"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return null
    if (text.isEmpty()) return null
    if (text.toByteArray(Charsets.UTF_8).size > MAX_CLIP_BYTES) return null
    return text
}

suspend fun pushClip(commands: MachineCommands, text: String?): ClipPushResult {
    if (text.isNullOrEmpty()) return ClipPushResult.Empty
    if (text.toByteArray(Charsets.UTF_8).size > MAX_CLIP_BYTES) return ClipPushResult.TooLarge
    return when (val result = commands.run("clip.push", buildJsonObject { put("text", text) })) {
        is CommandResult.Ok -> ClipPushResult.Sent
        is CommandResult.Failed -> when {
            result.error.roleDenied -> ClipPushResult.Role
            else -> when (result.error.code) {
                "secret" -> ClipPushResult.Secret
                "limit" -> ClipPushResult.TooLarge
                "denied" -> ClipPushResult.Denied
                "offline", "timeout" -> ClipPushResult.Offline
                else -> ClipPushResult.Failed
            }
        }
    }
}

fun clipResultText(result: ClipPushResult): UiText = UiText.Res(
    when (result) {
        ClipPushResult.Sent -> R.string.clip_sent
        ClipPushResult.Empty -> R.string.clip_empty
        ClipPushResult.TooLarge -> R.string.clip_too_large
        ClipPushResult.Secret -> R.string.clip_secret
        ClipPushResult.Denied -> R.string.clip_denied
        ClipPushResult.Role -> R.string.err_role_denied
        ClipPushResult.Offline -> R.string.err_offline
        ClipPushResult.Failed -> R.string.clip_failed
    },
)

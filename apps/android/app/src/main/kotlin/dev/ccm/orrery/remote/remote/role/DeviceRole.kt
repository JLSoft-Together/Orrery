package dev.ccm.orrery.remote.remote.role

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

enum class DeviceRole {
    View,
    Chat,
    Full,
    ;

    val canChat: Boolean
        get() = this != View

    val canFull: Boolean
        get() = this == Full
}

fun parseDeviceRole(raw: JsonElement?): DeviceRole {
    if (raw == null || raw is JsonNull) return DeviceRole.Full
    val text = (raw as? JsonPrimitive)?.takeIf { it.isString }?.content
    return when (text) {
        "full" -> DeviceRole.Full
        "chat" -> DeviceRole.Chat
        else -> DeviceRole.View
    }
}

fun roleOfHello(hello: JsonObject?): DeviceRole = parseDeviceRole(hello?.get("role"))

fun isShellText(text: String): Boolean = text.trimStart().startsWith('!')

fun canSendText(role: DeviceRole, text: String): Boolean = if (isShellText(text)) role.canFull else role.canChat

fun isRoleDenied(detail: String?): Boolean = detail == "role"

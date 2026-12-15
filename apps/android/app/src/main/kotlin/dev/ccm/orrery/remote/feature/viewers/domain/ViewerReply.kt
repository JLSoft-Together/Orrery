package dev.ccm.orrery.remote.feature.viewers.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

const val SLOW_COMMAND_MILLIS = 70_000L

class ViewerFailure(val code: String, val detail: String? = null, val fromData: Boolean = false) : Exception(code)

sealed interface ViewerReply {
    data class Done(val data: JsonElement) : ViewerReply {
        val map: JsonObject
            get() = data as? JsonObject ?: JsonObject(emptyMap())

        val list: JsonArray
            get() = data as? JsonArray ?: JsonArray(emptyList())
    }

    data object Pending : ViewerReply

    data object Cancelled : ViewerReply
}

fun parseViewerReply(reply: JsonObject): ViewerReply {
    if ((reply["cancelled"] as? JsonPrimitive)?.content == "true") return ViewerReply.Cancelled
    if (reply["confirm"].let { it != null && it !is JsonNull }) return ViewerReply.Pending
    val data = reply["data"]
    if (data == null || data is JsonNull) throw ViewerFailure("denied")
    if (data is JsonObject && (data["ok"] as? JsonPrimitive)?.content == "false") {
        val error = (data["error"] as? JsonPrimitive)?.takeIf { it.isString }?.content
        val detail = (data["detail"] as? JsonPrimitive)?.takeIf { it.isString }?.content
        throw ViewerFailure(error ?: "failed", detail, fromData = true)
    }
    return ViewerReply.Done(data)
}

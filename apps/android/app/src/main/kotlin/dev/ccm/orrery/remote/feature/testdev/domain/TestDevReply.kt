package dev.ccm.orrery.remote.feature.testdev.domain

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

class TestDevFailure(val code: String, val detail: String? = null) : Exception(code)

sealed interface TestDevReply {
    data class Done(val data: JsonElement) : TestDevReply

    data object Pending : TestDevReply

    data object Cancelled : TestDevReply
}

fun parseTestDevReply(reply: JsonObject): TestDevReply {
    if ((reply["cancelled"] as? JsonPrimitive)?.content == "true") return TestDevReply.Cancelled
    if (reply["confirm"].let { it != null && it !is JsonNull }) return TestDevReply.Pending
    val data = reply["data"]
    if (data == null || data is JsonNull) throw TestDevFailure("denied")
    if (data is JsonObject && (data["ok"] as? JsonPrimitive)?.content == "false") {
        val error = (data["error"] as? JsonPrimitive)?.takeIf { it.isString }?.content
        val detail = (data["detail"] as? JsonPrimitive)?.takeIf { it.isString }?.content
        throw TestDevFailure(error ?: "failed", detail)
    }
    return TestDevReply.Done(data)
}

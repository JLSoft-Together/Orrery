package dev.ccm.orrery.remote.feature.checklist.data

import dev.ccm.orrery.remote.feature.checklist.domain.ChecklistData
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

sealed interface ChecklistCall {
    data class Done(val data: JsonObject) : ChecklistCall

    data object Pending : ChecklistCall

    data object Cancelled : ChecklistCall

    data class Failed(val code: String, val detail: String?, val roleDenied: Boolean, val command: CommandError? = null) : ChecklistCall
}

class ChecklistApi(private val commands: MachineCommands) {
    suspend fun get(dir: String): ChecklistCall = call("checklist.get", buildJsonObject { put("dir", dir) })

    suspend fun toggle(dir: String, id: String, done: Boolean): ChecklistCall = call(
        "checklist.toggle",
        buildJsonObject {
            put("dir", dir)
            put("id", id)
            put("done", done)
        },
    )

    suspend fun run(dir: String): ChecklistCall = call("checklist.run", buildJsonObject { put("dir", dir) })

    private suspend fun call(type: String, fields: JsonObject): ChecklistCall {
        val reply = when (val result = commands.run(type, fields)) {
            is CommandResult.Failed -> return ChecklistCall.Failed(result.error.code, result.error.detail, result.error.roleDenied, result.error)
            is CommandResult.Ok -> result.reply
        }
        if ((reply["cancelled"] as? JsonPrimitive)?.booleanOrNull == true) return ChecklistCall.Cancelled
        if (reply["confirm"] != null) return ChecklistCall.Pending
        val data = reply["data"] ?: return ChecklistCall.Failed("denied", null, false)
        if (data !is JsonObject) return ChecklistCall.Done(JsonObject(emptyMap()))
        if ((data["ok"] as? JsonPrimitive)?.booleanOrNull == false) {
            val error = (data["error"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: "failed"
            val detail = (data["detail"] as? JsonPrimitive)?.takeIf { it.isString }?.content
            return ChecklistCall.Failed(error, detail, detail == "role")
        }
        return ChecklistCall.Done(data)
    }
}

fun ChecklistCall.toData(): ChecklistData = ChecklistData.parse((this as? ChecklistCall.Done)?.data ?: JsonObject(emptyMap()))

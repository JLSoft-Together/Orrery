package dev.ccm.orrery.remote.feature.prompts.data

import dev.ccm.orrery.remote.feature.prompts.domain.PromptDraft
import dev.ccm.orrery.remote.feature.prompts.domain.PromptFailure
import dev.ccm.orrery.remote.feature.prompts.domain.PromptList
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.booleanOrNull

sealed interface PromptCall<out T> {
    data class Done<T>(val value: T) : PromptCall<T>

    data class Failed(val failure: PromptFailure) : PromptCall<Nothing>
}

class PromptsApi(private val commands: MachineCommands) {
    suspend fun list(paneKey: String?): PromptCall<PromptList> {
        val fields = buildJsonObject { if (paneKey != null) put("paneKey", JsonPrimitive(paneKey)) }
        return when (val call = call("prompts.list", fields)) {
            is PromptCall.Done -> PromptCall.Done(PromptList.parse(call.value))
            is PromptCall.Failed -> call
        }
    }

    suspend fun save(draft: PromptDraft): PromptCall<Unit> = unit(call("prompts.save", draft.toFields()))

    suspend fun delete(id: String): PromptCall<Unit> =
        unit(call("prompts.delete", buildJsonObject { put("promptId", JsonPrimitive(id)) }))

    private fun unit(call: PromptCall<JsonObject>): PromptCall<Unit> = when (call) {
        is PromptCall.Done -> PromptCall.Done(Unit)
        is PromptCall.Failed -> call
    }

    private suspend fun call(type: String, fields: JsonObject): PromptCall<JsonObject> {
        val reply = when (val result = commands.run(type, fields)) {
            is CommandResult.Failed -> return PromptCall.Failed(PromptFailure(result.error.code, result.error))
            is CommandResult.Ok -> result.reply
        }
        if ((reply["cancelled"] as? JsonPrimitive)?.booleanOrNull == true) return PromptCall.Failed(PromptFailure("cancelled"))
        if (reply["confirm"] != null) return PromptCall.Failed(PromptFailure("pending"))
        val data = reply["data"] ?: return PromptCall.Failed(PromptFailure("denied"))
        if (data !is JsonObject) return PromptCall.Done(JsonObject(emptyMap()))
        if ((data["ok"] as? JsonPrimitive)?.booleanOrNull == false) {
            val error = (data["error"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: "failed"
            return PromptCall.Failed(PromptFailure(error))
        }
        return PromptCall.Done(data)
    }
}

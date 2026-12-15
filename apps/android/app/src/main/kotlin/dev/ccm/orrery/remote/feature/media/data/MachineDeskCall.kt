package dev.ccm.orrery.remote.feature.media.data

import dev.ccm.orrery.remote.feature.media.domain.DeskCall
import dev.ccm.orrery.remote.feature.media.domain.DeskFailure
import dev.ccm.orrery.remote.feature.media.domain.DeskReply
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull

class MachineDeskCall(private val commands: MachineCommands) : DeskCall {
    override suspend fun call(type: String, fields: JsonObject?, timeoutMillis: Long?): DeskReply {
        val reply = when (val result = commands.run(type, fields, timeoutMillis)) {
            is CommandResult.Failed -> throw DeskFailure(result.error.code, result.error.detail)
            is CommandResult.Ok -> result.reply
        }
        if ((reply["cancelled"] as? JsonPrimitive)?.booleanOrNull == true) return DeskReply(cancelled = true)
        if (reply["confirm"] != null) return DeskReply(pending = true)
        val data = reply["data"] ?: throw DeskFailure("denied")
        if (data is JsonObject && (data["ok"] as? JsonPrimitive)?.booleanOrNull == false) {
            val error = (data["error"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: "failed"
            val detail = (data["detail"] as? JsonPrimitive)?.takeIf { it.isString }?.content
            throw DeskFailure(error, detail)
        }
        return DeskReply(data = data)
    }
}

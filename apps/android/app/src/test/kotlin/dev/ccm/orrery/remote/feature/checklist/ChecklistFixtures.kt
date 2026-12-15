package dev.ccm.orrery.remote.feature.checklist

import dev.ccm.orrery.remote.feature.checklist.data.ChecklistFeed
import dev.ccm.orrery.remote.feature.checklist.data.ChecklistSource
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.ConfirmAsk
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

const val ROOT = "C:\\work\\alpha"

val CL_READY = LinkState(LinkStatus.Ready, LinkRoute.Lan)

fun item(id: String, text: String, done: Boolean, by: String = "owner"): JsonObject = buildJsonObject {
    put("id", id)
    put("text", text)
    put("done", done)
    put("by", by)
    put("at", 1)
}

fun listData(
    items: List<JsonObject> = emptyList(),
    script: String = "npm run qa",
    state: String = "idle",
    checkHead: String = "aaa1111",
    head: String = "aaa1111",
): JsonObject = buildJsonObject {
    put("ok", true)
    put("items", JsonArray(items))
    put("check", buildJsonObject { put("script", script); put("state", state); put("at", 1); put("head", checkHead) })
    put("head", head)
}

fun reply(data: JsonElement?): CommandResult = CommandResult.Ok(buildJsonObject { if (data != null) put("data", data) })

class FakeChecklistCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    var responder: (String, JsonObject?) -> CommandResult = { _, _ -> reply(listData()) }
    override var link: LinkState = CL_READY

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return responder(type, fields)
    }

    fun count(type: String) = calls.count { it.first == type }

    fun of(type: String) = calls.filter { it.first == type }.map { it.second!! }
}

class FakeChecklistSource(role: String = "full") : ChecklistSource {
    val feed = MutableStateFlow(ChecklistFeed("Mac mini", CL_READY, MachineView(hello = buildJsonObject { put("role", role) })))
    val fake = FakeChecklistCommands()

    fun confirms(count: Int) {
        feed.value = feed.value.copy(
            view = feed.value.view.copy(confirms = List(count) { ConfirmAsk("c$it", "t", null, "ok", "no", 0) }),
        )
    }

    override fun feed(machineId: String): Flow<ChecklistFeed> = feed

    override fun commands(machineId: String): MachineCommands = fake
}

fun failed(code: String, detail: String? = null): CommandResult =
    CommandResult.Ok(buildJsonObject { put("data", buildJsonObject { put("ok", false); put("error", code); if (detail != null) put("detail", detail) }) })

fun transport(code: String): CommandResult = CommandResult.Failed(CommandError(code, null, null))

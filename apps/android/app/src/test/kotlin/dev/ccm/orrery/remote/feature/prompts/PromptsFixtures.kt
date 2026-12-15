package dev.ccm.orrery.remote.feature.prompts

import dev.ccm.orrery.remote.feature.prompts.data.PromptsFeed
import dev.ccm.orrery.remote.feature.prompts.data.PromptsSource
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

val PROMPTS_READY = LinkState(LinkStatus.Ready, LinkRoute.Lan)

fun promptJson(
    id: String,
    title: String,
    body: String,
    text: String? = null,
    missing: List<String>? = null,
    local: Boolean = false,
    scope: String = "all",
    extra: Map<String, JsonElement> = emptyMap(),
): JsonObject = buildJsonObject {
    put("id", id)
    put("title", title)
    put("body", body)
    put("scope", scope)
    put("updatedAt", 1)
    if (text != null) put("text", text)
    if (missing != null) put("missing", JsonArray(missing.map { JsonPrimitive(it) }))
    if (local) put("local", true)
    extra.forEach { (k, v) -> put(k, v) }
}

fun listReply(items: List<JsonObject>, hidden: Int = 0, more: Int = 0): CommandResult = CommandResult.Ok(
    buildJsonObject {
        put(
            "data",
            buildJsonObject {
                put("ok", true)
                put("items", JsonArray(items))
                put("hidden", hidden)
                if (more > 0) put("more", more)
            },
        )
    },
)

fun okReply(): CommandResult = CommandResult.Ok(buildJsonObject { put("data", buildJsonObject { put("ok", true); put("id", "n1") }) })

fun deskError(code: String): CommandResult =
    CommandResult.Ok(buildJsonObject { put("data", buildJsonObject { put("ok", false); put("error", code) }) })

fun helloWith(role: String = "full", cap: Boolean = true): JsonObject = buildJsonObject {
    put("role", role)
    put("chat", 1)
    put("caps", JsonArray(if (cap) listOf(JsonPrimitive("prompts")) else emptyList()))
}

class FakePromptsCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    var responder: (String, JsonObject?) -> CommandResult = { _, _ -> CommandResult.Ok(JsonObject(emptyMap())) }
    override var link: LinkState = PROMPTS_READY

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return responder(type, fields)
    }

    fun of(type: String) = calls.filter { it.first == type }

    fun failWith(code: String) {
        responder = { _, _ -> CommandResult.Failed(CommandError(code, null, null)) }
    }
}

class FakePromptsSource(role: String = "full", cap: Boolean = true) : PromptsSource {
    val feed = MutableStateFlow(PromptsFeed("Mac mini", PROMPTS_READY, MachineView(hello = helloWith(role, cap))))
    val bus = MutableSharedFlow<JsonObject>(extraBufferCapacity = 16)
    val commandsFake = FakePromptsCommands()

    fun setHello(role: String = "full", cap: Boolean = true) {
        feed.value = PromptsFeed("Mac mini", PROMPTS_READY, MachineView(hello = helloWith(role, cap)))
    }

    override fun feed(machineId: String): Flow<PromptsFeed> = feed

    override fun commands(machineId: String): MachineCommands = commandsFake

    override fun events(machineId: String): Flow<JsonObject> = bus
}


package dev.ccm.orrery.remote.feature.clip

import dev.ccm.orrery.remote.feature.clip.data.ClipSource
import dev.ccm.orrery.remote.feature.clip.domain.Clipboard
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
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

val CLIP_READY = LinkState(LinkStatus.Ready, LinkRoute.Lan)

fun clipHello(role: String = "full", cap: Boolean = true): JsonObject = buildJsonObject {
    put("role", role)
    put("caps", JsonArray(if (cap) listOf(JsonPrimitive("clip")) else emptyList()))
}

class FakeClipCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    var error: CommandError? = null
    override var link: LinkState = CLIP_READY

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return error?.let { CommandResult.Failed(it) } ?: CommandResult.Ok(buildJsonObject { put("ok", true) })
    }
}

class FakeClipboard(var text: String? = null) : Clipboard {
    val written = mutableListOf<String>()
    var writeFails = false

    override suspend fun read(): String? = text

    override suspend fun write(text: String) {
        if (writeFails) error("denied")
        written += text
    }
}

class FakeClipSource(role: String = "full", cap: Boolean = true) : ClipSource {
    val view = MutableStateFlow(MachineView(hello = clipHello(role, cap)))
    val bus = MutableSharedFlow<JsonObject>(extraBufferCapacity = 16)
    val fake = FakeClipCommands()

    override fun view(machineId: String): Flow<MachineView> = view

    override fun commands(machineId: String): MachineCommands = fake

    override fun events(machineId: String): Flow<JsonObject> = bus
}

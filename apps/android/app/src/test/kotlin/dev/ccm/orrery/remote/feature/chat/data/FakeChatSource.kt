package dev.ccm.orrery.remote.feature.chat.data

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
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

val READY = LinkState(LinkStatus.Ready, LinkRoute.Lan)

class FakeChatCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    var responder: (String, JsonObject?) -> CommandResult = { _, _ -> CommandResult.Ok(buildJsonObject { }) }
    override var link: LinkState = READY

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return responder(type, fields)
    }

    fun types(): List<String> = calls.map { it.first }

    fun failWith(code: String) {
        responder = { _, _ -> CommandResult.Failed(CommandError(code, null, null)) }
    }
}

class FakeChatSource(initial: ChatFeed = ChatFeed("Mac mini", READY, MachineView())) : ChatSource {
    val feed = MutableStateFlow(initial)
    val bus = MutableSharedFlow<JsonObject>(extraBufferCapacity = 64)
    val commandsFake = FakeChatCommands()
    var retries = 0

    override fun feed(machineId: String): Flow<ChatFeed> = feed

    override fun commands(machineId: String): MachineCommands = commandsFake

    override fun events(machineId: String): Flow<JsonObject> = bus

    override fun retry(machineId: String) {
        retries++
    }
}

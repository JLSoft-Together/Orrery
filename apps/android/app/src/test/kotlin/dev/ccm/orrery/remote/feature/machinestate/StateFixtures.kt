package dev.ccm.orrery.remote.feature.machinestate

import dev.ccm.orrery.remote.feature.machinestate.data.MachineStateSource
import dev.ccm.orrery.remote.feature.machinestate.data.StateFeed
import dev.ccm.orrery.remote.feature.machinestate.data.StateMachine
import dev.ccm.orrery.remote.feature.pipeline.FakePipelineCommands
import dev.ccm.orrery.remote.feature.pipeline.PIPELINE_READY
import dev.ccm.orrery.remote.feature.pipeline.helloOf
import dev.ccm.orrery.remote.feature.pipeline.jsonOf
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.serialization.json.JsonObject

fun stateReply(agents: Int = 1, ahead: Int = 2, behind: Int = 1): JsonObject {
    val list = (1..agents).joinToString(",") { "\"p$it\"" }
    return jsonOf(
        """{"ok":true,"data":{"at":1765800000,"panes":4,"projects":[{"name":"Orrery","branch":"master","ahead":$ahead,"behind":$behind,
        "handoff":{"name":"HANDOFF-2026-12-15-1000.md","at":1765800000000},"pipeline":3,"agents":[$list]}]}}""",
    )
}

val STATE_WORKSPACE: JsonObject = jsonOf(
    """{"tabs":[{"key":"t1","panes":[{"key":"p1","title":"Claude 1"},{"key":"p2","title":"Codex 2"}]}]}""",
)

fun stateFeed(role: String? = null) = StateFeed(PIPELINE_READY, MachineView(workspace = STATE_WORKSPACE, hello = helloOf(role), stale = false))

class FakeStateSource(
    machines: List<StateMachine> = listOf(StateMachine("m1", "Fake Desktop")),
    feeds: Map<String, StateFeed> = machines.associate { it.id to stateFeed() },
) : MachineStateSource {
    val machineFlow = MutableStateFlow(machines)
    val feedFlow = MutableStateFlow(feeds)
    val commands = FakePipelineCommands()
    val fetched = mutableListOf<String>()
    var reply: (String) -> CommandResult = { CommandResult.Ok(stateReply()) }

    override val machines: Flow<List<StateMachine>> = machineFlow

    override val feeds: Flow<Map<String, StateFeed>> = feedFlow

    override fun commands(machineId: String): MachineCommands = commands

    override suspend fun fetchState(machineId: String): CommandResult {
        fetched += machineId
        return reply(machineId)
    }
}

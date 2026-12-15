package dev.ccm.orrery.remote.feature.pipeline

import dev.ccm.orrery.remote.feature.pipeline.data.PipelineFeed
import dev.ccm.orrery.remote.feature.pipeline.data.PipelineSource
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject

val PIPELINE_READY = LinkState(LinkStatus.Ready, LinkRoute.Lan)

fun jsonOf(text: String): JsonObject = Json.parseToJsonElement(text) as JsonObject

const val SAMPLE_PIPELINE = """
{"projects":[{"name":"api","pane":"p1",
 "pipelines":[{"id":"pipeline","kind":"v120","status":"waiting","waiting":{"gate":"G2","note":"approve"},
   "phases":[{"id":"w1","status":"done"},{"id":"w2","status":"running"},{"id":"w3","status":"todo"}]}],
 "wps":[
  {"n":"3","report":"PARTIAL","pane":"p2","diff":{"files":2,"added":10,"removed":1,"ahead":1,"merged":false}},
  {"n":"5"},
  {"n":"7","report":"DONE","diff":{"files":1,"added":1,"removed":0,"ahead":0,"merged":true}}]}]}
"""

fun sampleReply(): JsonObject = jsonOf("""{"ok":true,"data":$SAMPLE_PIPELINE}""")

fun helloOf(role: String?): JsonObject = jsonOf(if (role == null) "{}" else """{"role":"$role"}""")

val SAMPLE_WORKSPACE: JsonObject = jsonOf(
    """{"tabs":[{"key":"t1","panes":[
      {"key":"p1","kind":"term","title":"Claude 1","agent":"claude","sessionId":"s1"},
      {"key":"p2","kind":"term","title":"Shell","sessionId":"s2"}]}]}""",
)

class FakePipelineCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    var failure: CommandError? = null
    var reply: JsonObject = buildJsonObject { }
    override var link: LinkState = PIPELINE_READY

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return failure?.let { CommandResult.Failed(it) } ?: CommandResult.Ok(reply)
    }
}

class FakePipelineSource(
    feed: PipelineFeed = PipelineFeed("Mac", PIPELINE_READY, MachineView(workspace = SAMPLE_WORKSPACE, hello = helloOf(null), stale = false)),
) : PipelineSource {
    val feedFlow = MutableStateFlow(feed)
    val commands = FakePipelineCommands()
    var fetches = 0
    var reply: () -> CommandResult = { CommandResult.Ok(sampleReply()) }

    override fun feed(machineId: String): Flow<PipelineFeed> = feedFlow

    override fun commands(machineId: String): MachineCommands = commands

    override suspend fun fetchPipeline(machineId: String): CommandResult {
        fetches++
        return reply()
    }
}

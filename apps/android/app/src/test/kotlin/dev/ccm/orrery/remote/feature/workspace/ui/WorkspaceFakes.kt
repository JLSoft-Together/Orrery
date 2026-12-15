package dev.ccm.orrery.remote.feature.workspace.ui

import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceFeed
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceSource
import dev.ccm.orrery.remote.feature.workspace.domain.agentPane
import dev.ccm.orrery.remote.feature.workspace.domain.tab
import dev.ccm.orrery.remote.feature.workspace.domain.workspace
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
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject

val READY = LinkState(LinkStatus.Ready, LinkRoute.Lan)

fun sampleWorkspace(): JsonObject = workspace(
    listOf(
        tab("t1", listOf(agentPane("a", title = "Refactor auth", rail = "working", branch = "main"), agentPane("b", title = "Fix tests", rail = "asked", waitText = "Run npm test?")), project = "/w/alpha"),
        tab("t2", listOf(agentPane("c", title = "Docs", agent = "codex", rail = "done")), project = "/w/beta"),
    ),
    closed = 1,
)

fun viewOf(
    workspace: JsonObject? = sampleWorkspace(),
    updatedAt: Long? = 1_000L,
    fromCache: Boolean = false,
    stale: Boolean = false,
    hello: JsonObject? = null,
    confirms: List<ConfirmAsk> = emptyList(),
): MachineView = MachineView(workspace = workspace, updatedAt = updatedAt, fromCache = fromCache, stale = stale, hello = hello, confirms = confirms)

class FakeCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    var failure: CommandError? = null
    override var link: LinkState = READY

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return failure?.let { CommandResult.Failed(it) } ?: CommandResult.Ok(buildJsonObject { })
    }
}

class FakeWorkspaceSource(initial: WorkspaceFeed = WorkspaceFeed("Mac mini", READY, viewOf())) : WorkspaceSource {
    val feed = MutableStateFlow(initial)
    val grid = MutableStateFlow(false)
    val lastTabs = MutableStateFlow<String?>(null)
    val commandsFake = FakeCommands()
    val calls = mutableListOf<String>()

    override fun feed(machineId: String): Flow<WorkspaceFeed> = feed
    override fun commands(machineId: String): MachineCommands = commandsFake
    override fun retry(machineId: String) { calls += "retry" }
    override suspend fun resync(machineId: String) { calls += "resync" }
    override suspend fun answerConfirm(machineId: String, cid: String, ok: Boolean) { calls += "confirm:$cid:$ok" }
    override suspend fun forget(machineId: String) { calls += "forget" }
    override fun lastTab(machineId: String): Flow<String?> = lastTabs
    override suspend fun rememberTab(machineId: String, tabKey: String) { calls += "tab:$tabKey"; lastTabs.value = tabKey }
    override val gridMode: Flow<Boolean> = grid.map { it }
    override suspend fun setGridMode(grid: Boolean) { calls += "grid:$grid"; this.grid.value = grid }
}

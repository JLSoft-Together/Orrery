package dev.ccm.orrery.remote.feature.queue

import dev.ccm.orrery.remote.feature.queue.data.QueueFeed
import dev.ccm.orrery.remote.feature.queue.data.QueueSource
import dev.ccm.orrery.remote.feature.queue.domain.QueueWorkspace
import dev.ccm.orrery.remote.feature.queue.domain.parseQueueWorkspace
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

val QUEUE_READY = LinkState(LinkStatus.Ready, LinkRoute.Lan)
val QUEUE_OFFLINE = LinkState(LinkStatus.Offline)

fun menuJson(sig: String, question: String = "Proceed?"): JsonObject = buildJsonObject {
    put("sig", sig)
    put("kind", "ask")
    put("question", question)
    put(
        "items",
        buildJsonArray {
            add(buildJsonObject { put("index", 1); put("label", "Yes") })
            add(buildJsonObject { put("index", 2); put("label", "No") })
        },
    )
    put("numbered", true)
    put("confident", true)
}

fun paneJson(
    key: String,
    rail: String = "asked",
    since: String? = null,
    menu: JsonObject? = null,
    question: String? = null,
    snoozed: Boolean = false,
): JsonObject = buildJsonObject {
    put("key", key)
    put("kind", "term")
    put("title", "pane $key")
    put("rail", rail)
    put("agent", "claude")
    put("terminalId", "t-$key")
    put("sessionId", "s-$key")
    put("attention", "waiting")
    if (question != null) put("question", question)
    if (snoozed) put("snoozed", true)
    if (since != null) put("inbox", buildJsonObject { put("reason", "question"); put("since", since) })
    if (menu != null) put("menu", menu)
}

fun workspaceJson(vararg panes: JsonObject): JsonObject = buildJsonObject {
    put(
        "tabs",
        buildJsonArray {
            add(
                buildJsonObject {
                    put("key", "t1")
                    put("project", "C:\\work\\api")
                    put("tree", buildJsonObject { put("pane", (panes.first()["key"] as JsonPrimitive).content) })
                    put("panes", JsonArray(panes.toList()))
                },
            )
        },
    )
}

fun modelOf(vararg panes: JsonObject): QueueWorkspace = parseQueueWorkspace(workspaceJson(*panes))

fun helloOf(cap: Boolean = true, danger: List<String> = emptyList(), role: String? = null, chat: Boolean = false): JsonObject = buildJsonObject {
    put("caps", buildJsonArray { if (cap) add(JsonPrimitive("queue")) })
    if (danger.isNotEmpty()) put("dangerRules", buildJsonArray { danger.forEach { add(JsonPrimitive(it)) } })
    if (role != null) put("role", role)
    if (chat) put("chat", 1)
}

fun queueFeed(
    vararg panes: JsonObject,
    link: LinkState = QUEUE_READY,
    stale: Boolean = false,
    hello: JsonObject = helloOf(),
): QueueFeed = QueueFeed("Mac", link, MachineView(workspace = workspaceJson(*panes), stale = stale, hello = hello))

class QueueFakeCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    var responder: (String, JsonObject?) -> CommandResult = { type, fields ->
        CommandResult.Ok(
            if (type == "ws.snooze") {
                buildJsonObject { put("ok", true); fields?.get("minutes")?.let { put("minutes", it) } }
            } else {
                buildJsonObject { }
            },
        )
    }
    override var link: LinkState = QUEUE_READY

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return responder(type, fields)
    }

    fun sent(type: String): List<JsonObject?> = calls.filter { it.first == type }.map { it.second }

    fun fail(type: String, code: String) {
        val previous = responder
        responder = { t, f -> if (t == type) CommandResult.Failed(CommandError(code, null, null)) else previous(t, f) }
    }
}

class FakeQueueSource(initial: QueueFeed, val fake: QueueFakeCommands = QueueFakeCommands()) : QueueSource {
    val feed = MutableStateFlow(initial)
    var retries = 0

    override fun feed(machineId: String): Flow<QueueFeed> = feed

    override fun commands(machineId: String): MachineCommands = fake

    override fun retry(machineId: String) {
        retries++
    }
}

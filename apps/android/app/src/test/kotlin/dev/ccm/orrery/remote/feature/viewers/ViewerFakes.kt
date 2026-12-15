package dev.ccm.orrery.remote.feature.viewers

import dev.ccm.orrery.remote.feature.viewers.data.ViewerApi
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

const val ROOT = "C:\\work\\alpha"

fun okReply(data: JsonElement): CommandResult = CommandResult.Ok(buildJsonObject { put("re", "x"); put("ok", true); put("data", data) })

fun confirmReply(): CommandResult = CommandResult.Ok(buildJsonObject { put("re", "x"); put("ok", true); put("confirm", "cid1") })

fun cancelledReply(): CommandResult = CommandResult.Ok(buildJsonObject { put("re", "x"); put("ok", true); put("cancelled", true) })

fun dataFail(code: String, detail: String? = null): CommandResult = okReply(
    buildJsonObject {
        put("ok", false)
        put("error", code)
        if (detail != null) put("detail", detail)
    },
)

fun cmdFail(code: String, detail: String? = null): CommandResult = CommandResult.Failed(CommandError(code, detail, null))

fun dirJson(name: String, path: String, directory: Boolean, out: Boolean = false): JsonObject = buildJsonObject {
    put("name", name)
    put("path", path)
    put("directory", directory)
    put("outOfRoot", out)
}

fun arr(vararg items: JsonElement): JsonArray = buildJsonArray { items.forEach { add(it) } }

fun fileJson(text: String, mtime: Long = 100, kind: String = "text", lang: String = "dart", path: String = "$ROOT\\main.dart"): JsonObject = buildJsonObject {
    put("kind", kind)
    put("path", path)
    put("size", text.length)
    put("mtimeMs", mtime)
    put("text", text)
    put("lang", lang)
}

fun statusJson(vararg entries: JsonObject): JsonObject = buildJsonObject {
    put("ok", true)
    put("root", ROOT)
    put("branch", "main")
    put("entries", JsonArray(entries.toList()))
    put("truncated", false)
}

fun entryJson(path: String, x: String, y: String, kind: String = "modified"): JsonObject = buildJsonObject {
    put("path", path)
    put("x", x)
    put("y", y)
    put("kind", kind)
}

fun roleHello(role: String): JsonObject = buildJsonObject { put("role", JsonPrimitive(role)) }

class FakeViewerCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    val handlers = HashMap<String, (JsonObject?) -> CommandResult>()
    override var link: LinkState = LinkState(LinkStatus.Ready, LinkRoute.Lan)

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return handlers[type]?.invoke(fields) ?: okReply(JsonPrimitive(true))
    }

    fun on(type: String, handler: (JsonObject?) -> CommandResult) {
        handlers[type] = handler
    }

    fun types(): List<String> = calls.map { it.first }

    fun count(type: String): Int = calls.count { it.first == type }

    fun fieldsOf(type: String): JsonObject? = calls.last { it.first == type }.second
}

class FakeViewerSource(scope: CoroutineScope) : ViewerSource {
    val commands = FakeViewerCommands()
    val bus = MutableSharedFlow<JsonObject>(extraBufferCapacity = 64)
    val view = MutableStateFlow(MachineView(hello = roleHello("full")))
    private val api = ViewerApi(commands, bus, scope)

    override fun api(machineId: String): ViewerApi = api

    override fun view(machineId: String): Flow<MachineView> = view
}

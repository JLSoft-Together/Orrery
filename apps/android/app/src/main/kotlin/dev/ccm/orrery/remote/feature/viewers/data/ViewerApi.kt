package dev.ccm.orrery.remote.feature.viewers.data

import dev.ccm.orrery.remote.feature.viewers.domain.ViewerFailure
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerReply
import dev.ccm.orrery.remote.feature.viewers.domain.normPath
import dev.ccm.orrery.remote.feature.viewers.domain.parseViewerReply
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

class ViewerApi(
    private val commands: MachineCommands,
    val events: Flow<JsonObject>,
    private val scope: CoroutineScope,
) {
    private val lock = Any()
    private val watches = HashMap<String, Int>()
    private val roots = HashMap<String, String>()
    private var rewatch: Job? = null

    suspend fun call(type: String, fields: JsonObject? = null, timeoutMillis: Long? = null): ViewerReply =
        when (val result = commands.run(type, fields, timeoutMillis)) {
            is CommandResult.Ok -> parseViewerReply(result.reply)
            is CommandResult.Failed -> throw ViewerFailure(result.error.code, result.error.detail)
        }

    suspend fun map(type: String, fields: JsonObject? = null): JsonObject {
        val reply = call(type, fields)
        return (reply as? ViewerReply.Done)?.map ?: JsonObject(emptyMap())
    }

    fun watch(kind: String, root: String) {
        val key = "$kind|${normPath(root)}"
        val first: Boolean
        synchronized(lock) {
            val count = (watches[key] ?: 0) + 1
            watches[key] = count
            roots[key] = root
            first = count == 1
            if (rewatch == null) rewatch = startRewatch()
        }
        if (first) send(key, off = false)
    }

    fun unwatch(kind: String, root: String) {
        val key = "$kind|${normPath(root)}"
        var removed = false
        synchronized(lock) {
            val count = (watches[key] ?: 0) - 1
            if (count > 0) {
                watches[key] = count
                return
            }
            removed = watches.remove(key) != null
            if (watches.isEmpty()) {
                rewatch?.cancel()
                rewatch = null
            }
        }
        if (removed) send(key, off = true)
    }

    private fun startRewatch(): Job = events
        .filter { (it["t"] as? JsonPrimitive)?.content == "hello" }
        .onEach {
            val keys = synchronized(lock) { watches.keys.toList() }
            for (key in keys) send(key, off = false)
        }
        .launchIn(scope)

    private fun send(key: String, off: Boolean) {
        val root = synchronized(lock) { roots[key] } ?: return
        val kind = key.substringBefore('|')
        scope.launch {
            commands.run("$kind.${if (off) "unwatch" else "watch"}", buildJsonObject { put("root", JsonPrimitive(root)) })
        }
    }
}

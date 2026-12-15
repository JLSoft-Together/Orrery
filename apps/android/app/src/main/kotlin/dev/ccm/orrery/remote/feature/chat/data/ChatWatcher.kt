package dev.ccm.orrery.remote.feature.chat.data

import dev.ccm.orrery.remote.feature.chat.domain.ChatEvent
import dev.ccm.orrery.remote.feature.chat.domain.ChatLimits
import dev.ccm.orrery.remote.feature.chat.domain.ChatLog
import dev.ccm.orrery.remote.feature.chat.domain.ChatPage
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.store.asString
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

data class ChatReadState(
    val log: ChatLog,
    val loading: Boolean = true,
    val loadingOlder: Boolean = false,
    val unsupported: Boolean = false,
    val error: String? = null,
)

class ChatWatcher(
    private val paneKey: String,
    private val commands: MachineCommands,
    private val events: Flow<JsonObject>,
    private val scope: CoroutineScope,
    private val detached: CoroutineScope,
    private val cache: ChatLogCache? = null,
    private val cacheKey: String? = null,
) {
    private val initial = if (cacheKey != null && cache != null) cache.take(cacheKey, paneKey) else ChatLog(paneKey)
    private val flow = MutableStateFlow(ChatReadState(initial, loading = !initial.loaded))
    private val watching = AtomicBoolean(false)
    private val closed = AtomicBoolean(false)

    @Volatile
    private var paused = false

    val state: StateFlow<ChatReadState> = flow.asStateFlow()

    fun start() {
        scope.launch { events.collect(::onEvent) }
        scope.launch { watch() }
    }

    suspend fun watch() {
        if (closed.get() || paused || !watching.compareAndSet(false, true)) return
        try {
            val fields = buildJsonObject {
                put("paneKey", JsonPrimitive(paneKey))
                put("limit", JsonPrimitive(ChatLimits.PAGE))
            }
            when (val result = commands.run("chat.watch", fields)) {
                is CommandResult.Ok -> {
                    val page = ChatPage.parse(result.reply)
                    flow.update { s -> s.copy(log = if (page != null) s.log.addPage(page) else s.log, error = null, unsupported = false) }
                }
                is CommandResult.Failed -> {
                    val code = result.error.code
                    flow.update { s -> if (code == DENIED) s.copy(unsupported = true) else s.copy(error = code) }
                }
            }
        } finally {
            watching.set(false)
            flow.update { it.copy(loading = false) }
        }
    }

    suspend fun loadOlder() {
        val state = flow.value
        val before = state.log.older ?: return
        if (state.loadingOlder || closed.get()) return
        flow.update { it.copy(loadingOlder = true) }
        try {
            val fields = buildJsonObject {
                put("paneKey", JsonPrimitive(paneKey))
                state.log.gen?.let { put("gen", JsonPrimitive(it)) }
                put("before", JsonPrimitive(before))
                put("limit", JsonPrimitive(ChatLimits.PAGE))
            }
            val result = commands.run("chat.page", fields)
            if (result is CommandResult.Ok) {
                val page = ChatPage.parse(result.reply)
                if (page != null) flow.update { it.copy(log = it.log.addPage(page)) }
            }
        } finally {
            flow.update { it.copy(loadingOlder = false) }
        }
    }

    fun pause() {
        if (paused || closed.get()) return
        paused = true
        unwatch()
    }

    fun resume() {
        if (!paused || closed.get()) return
        paused = false
        scope.launch { watch() }
    }

    fun close() {
        if (!closed.compareAndSet(false, true)) return
        if (!paused) unwatch()
        if (cacheKey != null) cache?.keep(cacheKey, flow.value.log)
    }

    private suspend fun onEvent(event: JsonObject) {
        if (paused) return
        val type = event["t"].asString()
        if (type == "hello") {
            watch()
            return
        }
        if (type == null || !type.startsWith("chat.")) return
        val parsed = ChatEvent.parse(event) ?: return
        var stale = false
        flow.update { s ->
            val step = s.log.apply(parsed)
            stale = step.log.stale
            if (step.log === s.log) s else s.copy(log = step.log)
        }
        if (stale) scope.launch { watch() }
    }

    private fun unwatch() {
        detached.launch {
            commands.run("chat.unwatch", buildJsonObject { put("paneKey", JsonPrimitive(paneKey)) })
        }
    }

    private companion object {
        const val DENIED = "denied"
    }
}

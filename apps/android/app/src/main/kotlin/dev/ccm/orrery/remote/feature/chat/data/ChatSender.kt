package dev.ccm.orrery.remote.feature.chat.data

import dev.ccm.orrery.remote.feature.chat.domain.ChatItem
import dev.ccm.orrery.remote.feature.chat.domain.NEEDS_AUTH
import dev.ccm.orrery.remote.feature.chat.domain.OutboxItem
import dev.ccm.orrery.remote.feature.chat.domain.OutboxState
import dev.ccm.orrery.remote.feature.chat.domain.dropEchoed
import dev.ccm.orrery.remote.feature.chat.domain.seenIds
import dev.ccm.orrery.remote.feature.chat.domain.sendable
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.MachineCommands
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

const val SENT_TTL_MILLIS = 20_000L

class ChatSender(
    private val paneKey: String,
    private val commands: MachineCommands,
    private val scope: CoroutineScope,
    private val logItems: () -> List<ChatItem>,
    private val reauthorize: (suspend (String) -> Boolean)? = null,
    private val sentTtlMillis: Long = SENT_TTL_MILLIS,
) {
    private val flow = MutableStateFlow<List<OutboxItem>>(emptyList())
    private val timers = ConcurrentHashMap<Int, Job>()
    private val ids = AtomicInteger(1)

    val outbox: StateFlow<List<OutboxItem>> = flow.asStateFlow()

    suspend fun send(raw: String, authed: Boolean = false): Boolean {
        val text = sendable(raw) ?: return false
        val item = OutboxItem(ids.getAndIncrement(), text, seenIds(logItems()), authed)
        flow.update { it + item }
        return deliver(item.id)
    }

    suspend fun resend(id: Int): Boolean {
        if (find(id) == null) return false
        change(id) { it.copy(state = OutboxState.Sending, authRetried = false, error = null) }
        return deliver(id)
    }

    fun discard(id: Int) {
        timers.remove(id)?.cancel()
        flow.update { list -> list.filterNot { it.id == id } }
    }

    fun reconcile(items: List<ChatItem>) {
        val before = flow.value
        if (before.isEmpty()) return
        flow.update { dropEchoed(it, items) }
        val kept = flow.value.mapTo(HashSet()) { it.id }
        for (item in before) if (item.id !in kept) timers.remove(item.id)?.cancel()
    }

    fun close() {
        timers.values.forEach { it.cancel() }
        timers.clear()
    }

    private fun find(id: Int): OutboxItem? = flow.value.firstOrNull { it.id == id }

    private fun change(id: Int, edit: (OutboxItem) -> OutboxItem) {
        flow.update { list -> list.map { if (it.id == id) edit(it) else it } }
    }

    private suspend fun deliver(id: Int): Boolean {
        while (true) {
            val item = find(id) ?: return false
            when (val result = commands.run("ws.send", fieldsOf(item))) {
                is CommandResult.Ok -> {
                    change(id) { it.copy(state = OutboxState.Sent) }
                    timers[id] = scope.launch {
                        delay(sentTtlMillis)
                        timers.remove(id)
                        discard(id)
                    }
                    reconcile(logItems())
                    return true
                }
                is CommandResult.Failed -> {
                    val code = result.error.code
                    if (code == NEEDS_AUTH && retryAfterAuth(id)) continue
                    change(id) { it.copy(state = OutboxState.Unsent, error = code) }
                    return false
                }
            }
        }
    }

    private suspend fun retryAfterAuth(id: Int): Boolean {
        val ask = reauthorize ?: return false
        val item = find(id) ?: return false
        if (item.authRetried) return false
        change(id) { it.copy(authRetried = true) }
        val ok = try {
            ask(item.text)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            false
        }
        if (!ok) return false
        change(id) { it.copy(authed = true) }
        return true
    }

    private fun fieldsOf(item: OutboxItem): JsonObject = buildJsonObject {
        put("paneKey", JsonPrimitive(paneKey))
        put("text", JsonPrimitive(item.text))
        if (item.authed) put("authed", JsonPrimitive(true))
    }
}

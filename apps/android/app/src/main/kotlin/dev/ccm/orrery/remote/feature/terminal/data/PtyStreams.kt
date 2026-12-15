package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.feature.terminal.api.TerminalLimits
import dev.ccm.orrery.remote.feature.terminal.domain.PtyItem
import dev.ccm.orrery.remote.feature.terminal.domain.PtyJson
import dev.ccm.orrery.remote.remote.connection.MachineConnection
import dev.ccm.orrery.remote.remote.host.MachinePty
import dev.ccm.orrery.remote.remote.session.RemoteSession
import dev.ccm.orrery.remote.remote.wire.PtyFeed
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

class PtyStreams(
    private val connection: MachineConnection,
    private val scope: CoroutineScope,
    private val coalesceMillis: Long = TerminalLimits.INPUT_COALESCE_MILLIS,
    private val limit: Int = TerminalLimits.MAX_ATTACH,
) : MachinePty {
    private val lock = Any()
    private val entries = LinkedHashMap<Int, PtyAttachment>()
    private var next = 1
    private val jobs = listOf(
        scope.launch(start = CoroutineStart.UNDISPATCHED) { connection.ptyFeed.collect { onFeed(it) } },
        scope.launch(start = CoroutineStart.UNDISPATCHED) { connection.readySessions.collect { attachAll() } },
    )

    val machineId: String
        get() = connection.machineId

    val attachments: List<PtyAttachment>
        get() = synchronized(lock) { entries.values.toList() }

    override fun tails(): Map<String, ByteArray> = synchronized(lock) {
        entries.values.filter { it.tail.isNotEmpty() }.associate { it.paneKey to it.tail }
    }

    suspend fun attach(sessionId: String, cols: Int, rows: Int, paneKey: String? = null, initialTail: ByteArray? = null): PtyAttachment {
        val entry = synchronized(lock) {
            if (entries.size >= limit) throw RemoteCommandException("limit")
            PtyAttachment(next++, sessionId, paneKey ?: sessionId, cols, rows).also { created ->
                if (initialTail != null && initialTail.isNotEmpty()) {
                    created.appendTail(initialTail)
                    created.offer(PtyItem.Output(initialTail.copyOf()))
                }
                entries[created.stream] = created
            }
        }
        val session = connection.session
        if (session != null && connection.isReady) {
            try {
                sendAttach(session, entry)
            } catch (error: RemoteCommandException) {
                synchronized(lock) { entries.remove(entry.stream) }
                close(entry)
                throw error
            }
        }
        return entry
    }

    private suspend fun sendAttach(session: RemoteSession, entry: PtyAttachment) {
        session.request(
            "pty.attach",
            buildJsonObject {
                put("stream", JsonPrimitive(entry.stream))
                put("sessionId", JsonPrimitive(entry.sessionId))
                put("cols", JsonPrimitive(entry.cols))
                put("rows", JsonPrimitive(entry.rows))
                put("caps", JsonArray(PTY_CAPS.map { JsonPrimitive(it) }))
            },
        )
    }

    private suspend fun sendDetach(session: RemoteSession, entry: PtyAttachment) {
        session.request("pty.detach", buildJsonObject { put("stream", JsonPrimitive(entry.stream)) })
    }

    private suspend fun attachAll() {
        val session = connection.session ?: return
        for (entry in attachments) {
            if (entry.suspended) continue
            try {
                sendAttach(session, entry)
            } catch (error: RemoteCommandException) {
                entry.offerEvent("pty.error", "error" to error.code)
            }
        }
    }

    fun sendQueued(entry: PtyAttachment): Boolean {
        val bytes: ByteArray
        val claim: Boolean
        synchronized(lock) {
            if (entry.queuedBytes.size() == 0 || entry.suspended || connection.session == null || !connection.isReady || entries[entry.stream] == null) return false
            bytes = entry.queuedBytes.toByteArray()
            entry.queuedBytes.reset()
            claim = entry.queuedClaim
            entry.queuedClaim = false
            entry.emitFlushed(bytes.size)
        }
        input(entry, bytes, claim)
        return true
    }

    fun dropQueued(entry: PtyAttachment): Unit = synchronized(lock) {
        if (entry.queuedBytes.size() == 0) return
        entry.queuedBytes.reset()
        entry.queuedClaim = false
        entry.emitFlushed(0)
    }

    suspend fun detach(entry: PtyAttachment) {
        synchronized(lock) { entries.remove(entry.stream) } ?: return
        val session = connection.session
        if (session != null && connection.isReady && !entry.suspended) {
            try {
                sendDetach(session, entry)
            } catch (_: RemoteCommandException) {
            }
        }
        close(entry)
    }

    private fun close(entry: PtyAttachment) {
        synchronized(lock) {
            entry.throttle?.cancel()
            entry.throttle = null
        }
        entry.close()
    }

    override suspend fun suspendAll() {
        val session = connection.session
        val list = synchronized(lock) {
            entries.values.toList().onEach {
                it.suspended = true
                it.pendingInput.clear()
                it.pendingClaim = false
                it.throttle?.cancel()
                it.throttle = null
            }
        }
        for (entry in list) {
            if (session == null || !connection.isReady) continue
            try {
                sendDetach(session, entry)
            } catch (_: RemoteCommandException) {
            }
        }
    }

    override suspend fun resumeAll() {
        synchronized(lock) { entries.values.forEach { it.suspended = false } }
        if (connection.isReady) attachAll()
    }

    fun input(entry: PtyAttachment, bytes: ByteArray, claim: Boolean = false) {
        if (bytes.isEmpty()) return
        synchronized(lock) {
            if (entry.suspended) return
            val session = connection.session
            if (session == null || !connection.isReady) {
                entry.queue(bytes, claim)
                return
            }
            if (entry.throttle == null) {
                session.sendPtyInput(entry.stream, bytes, claim)
                entry.throttle = scope.launch { delay(coalesceMillis); flushInput(entry) }
                return
            }
            entry.pendingInput += bytes.copyOf()
            entry.pendingClaim = entry.pendingClaim || claim
        }
    }

    private fun flushInput(entry: PtyAttachment): Unit = synchronized(lock) {
        entry.throttle = null
        if (entry.pendingInput.isEmpty()) return
        val total = entry.pendingInput.sumOf { it.size }
        val bytes = ByteArray(total)
        var at = 0
        for (chunk in entry.pendingInput) {
            System.arraycopy(chunk, 0, bytes, at, chunk.size)
            at += chunk.size
        }
        entry.pendingInput.clear()
        val claim = entry.pendingClaim
        entry.pendingClaim = false
        val session = connection.session
        if (session == null || !connection.isReady) {
            entry.queue(bytes, claim)
            return
        }
        session.sendPtyInput(entry.stream, bytes, claim)
        entry.throttle = scope.launch { delay(coalesceMillis); flushInput(entry) }
    }

    private fun onFeed(item: PtyFeed) {
        when (item) {
            is PtyFeed.Output -> synchronized(lock) {
                val entry = entries[item.chunk.stream] ?: return
                entry.appendTail(item.chunk.bytes)
                entry.offer(PtyItem.Output(item.chunk.bytes))
            }
            is PtyFeed.Event -> onEvent(item)
        }
    }

    private fun onEvent(item: PtyFeed.Event) {
        val event = item.event
        val type = PtyJson.string(event["t"]) ?: return
        val stream = PtyJson.int(event["stream"]) ?: return
        val entry = synchronized(lock) {
            val entry = entries[stream] ?: return
            if (type == "pty.ready") entry.tail = ByteArray(0)
            val data = PtyJson.string(event["data"])
            if (type == "pty.snapshot" && data != null) {
                entry.tail = ByteArray(0)
                entry.appendTail(data.toByteArray(Charsets.UTF_8))
            }
            entry.offer(PtyItem.Event(event))
            entry
        }
        if (type == "pty.overflow") scope.launch { reattach(entry) }
    }

    private suspend fun reattach(entry: PtyAttachment) {
        val session = connection.session
        if (session == null || !connection.isReady || entry.suspended) return
        try {
            sendDetach(session, entry)
        } catch (error: RemoteCommandException) {
            if (error.code != "notFound") return
        }
        if (!connection.isReady || entry.suspended) return
        try {
            sendAttach(session, entry)
        } catch (error: RemoteCommandException) {
            entry.offerEvent("pty.error", "error" to error.code)
        }
    }

    override suspend fun dispose() {
        jobs.forEach { it.cancel() }
        val list = synchronized(lock) { entries.values.toList().also { entries.clear() } }
        list.forEach { close(it) }
    }

    companion object {
        val PTY_CAPS = listOf("pty.snapshot")
    }
}

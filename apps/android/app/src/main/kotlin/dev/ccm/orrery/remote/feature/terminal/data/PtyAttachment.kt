package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.feature.terminal.api.TerminalLimits
import dev.ccm.orrery.remote.feature.terminal.domain.PtyItem
import java.io.ByteArrayOutputStream
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.ReceiveChannel
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

class PtyAttachment internal constructor(
    val stream: Int,
    val sessionId: String,
    val paneKey: String,
    val cols: Int,
    val rows: Int,
) {
    private val inbox = Channel<PtyItem>(Channel.UNLIMITED)
    internal val pendingInput = ArrayList<ByteArray>()
    internal var pendingClaim = false
    internal val queuedBytes = ByteArrayOutputStream()
    internal var queuedClaim = false
    internal var throttle: Job? = null
    internal var suspended = false

    @Volatile
    var tail: ByteArray = ByteArray(0)
        internal set

    val feed: ReceiveChannel<PtyItem>
        get() = inbox

    val queued: Int
        get() = queuedBytes.size()

    internal fun offer(item: PtyItem) {
        inbox.trySend(item)
    }

    internal fun offerEvent(type: String, vararg fields: Pair<String, Any>) {
        offer(PtyItem.Event(eventOf(type, *fields)))
    }

    internal fun close() {
        inbox.close()
    }

    internal fun queue(bytes: ByteArray, claim: Boolean) {
        val room = TerminalLimits.QUEUE_BYTES - queuedBytes.size()
        if (room <= 0) return
        queuedBytes.write(bytes, 0, minOf(room, bytes.size))
        queuedClaim = queuedClaim || claim
        offerEvent("pty.queued", "bytes" to queuedBytes.size())
    }

    internal fun emitFlushed(bytes: Int) {
        offerEvent("pty.flushed", "bytes" to bytes)
    }

    internal fun appendTail(bytes: ByteArray) {
        tail = appendCapped(tail, bytes, TerminalLimits.TAIL_BYTES)
    }

    private fun eventOf(type: String, vararg fields: Pair<String, Any>): JsonObject = buildJsonObject {
        put("t", JsonPrimitive(type))
        put("stream", JsonPrimitive(stream))
        for ((key, value) in fields) {
            when (value) {
                is Number -> put(key, JsonPrimitive(value))
                else -> put(key, JsonPrimitive(value.toString()))
            }
        }
    }

    companion object {
        fun appendCapped(current: ByteArray, bytes: ByteArray, cap: Int): ByteArray {
            if (bytes.size >= cap) return bytes.copyOfRange(bytes.size - cap, bytes.size)
            val total = current.size + bytes.size
            val keepFrom = if (total > cap) total - cap else 0
            val out = ByteArray(total - keepFrom)
            val kept = current.size - keepFrom
            System.arraycopy(current, keepFrom, out, 0, kept)
            System.arraycopy(bytes, 0, out, kept, bytes.size)
            return out
        }
    }
}

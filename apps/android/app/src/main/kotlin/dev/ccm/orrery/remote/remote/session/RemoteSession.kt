package dev.ccm.orrery.remote.remote.session

import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.remote.wire.CloseCode
import dev.ccm.orrery.remote.remote.wire.FrameKind
import dev.ccm.orrery.remote.remote.wire.Inbox
import dev.ccm.orrery.remote.remote.wire.PtyChunk
import dev.ccm.orrery.remote.remote.wire.PtyFeed
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import dev.ccm.orrery.remote.remote.wire.SocketClosedException
import dev.ccm.orrery.remote.remote.wire.WireMessage
import dev.ccm.orrery.remote.remote.wire.WireSocket
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicLong
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Deferred
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

class RemoteSession(
    private val socket: WireSocket,
    private val inbox: Inbox,
    private val link: SecureLink,
    val viaRelay: Boolean,
    private val scope: CoroutineScope,
    private val clock: AppClock,
    val requestTimeoutMillis: Long = REQUEST_TIMEOUT_MILLIS,
) {
    private val pending = ConcurrentHashMap<String, CompletableDeferred<JsonObject>>()
    private val eventFlow = MutableSharedFlow<JsonObject>(extraBufferCapacity = BUFFER)
    private val ptyFlow = MutableSharedFlow<PtyChunk>(extraBufferCapacity = BUFFER)
    private val ptyFeedFlow = MutableSharedFlow<PtyFeed>(extraBufferCapacity = BUFFER)
    private val closedSignal = CompletableDeferred<Int?>()
    private val counter = AtomicLong(0)
    private val sendLock = Any()
    private var loop: Job? = null

    @Volatile
    private var pingOutstanding = false

    @Volatile
    private var pingAt: Long? = null

    @Volatile
    var onRtt: ((Long) -> Unit)? = null

    @Volatile
    var lastActivityMillis: Long = clock.nowMillis()
        private set

    val events: SharedFlow<JsonObject> = eventFlow.asSharedFlow()

    val ptyOutput: SharedFlow<PtyChunk> = ptyFlow.asSharedFlow()

    val ptyFeed: SharedFlow<PtyFeed> = ptyFeedFlow.asSharedFlow()

    val closed: Deferred<Int?>
        get() = closedSignal

    val isClosed: Boolean
        get() = closedSignal.isCompleted

    fun start() {
        if (loop != null) return
        loop = scope.launch { runLoop() }
    }

    private suspend fun runLoop() {
        var code: Int? = null
        try {
            while (true) {
                val message = inbox.next()
                lastActivityMillis = clock.nowMillis()
                if (message is WireMessage.Binary) handleCipher(message.bytes)
            }
        } catch (error: SocketClosedException) {
            code = error.code
        } catch (error: CancellationException) {
            code = socket.closeCode
            finish(code)
            throw error
        } catch (error: Exception) {
            code = CloseCode.HANDSHAKE
            scope.launch { socket.close(CloseCode.HANDSHAKE) }
        }
        finish(code)
    }

    private fun finish(code: Int?) {
        if (closedSignal.isCompleted) return
        val offline = RemoteCommandException("offline")
        for (entry in pending.values) entry.completeExceptionally(offline)
        pending.clear()
        closedSignal.complete(code)
    }

    private suspend fun handleCipher(cipher: ByteArray) {
        val frame = link.open(cipher) ?: return
        when (frame.kind) {
            FrameKind.JSON -> handleJson(frame.payload)
            FrameKind.PTY_OUT -> {
                val chunk = PtyChunk(frame.stream, frame.payload)
                ptyFlow.emit(chunk)
                ptyFeedFlow.emit(PtyFeed.Output(chunk))
            }
            FrameKind.PING -> if (pingOutstanding) {
                pingOutstanding = false
                val at = pingAt
                pingAt = null
                if (at != null) onRtt?.invoke(clock.nowMillis() - at)
            } else {
                sendFrame(FrameKind.PING, 0, ByteArray(0))
            }
        }
    }

    private suspend fun handleJson(payload: ByteArray) {
        val map = WireJson.decodeObject(payload) ?: return
        val re = (map["re"] as? JsonPrimitive)?.takeIf { it.isString }?.content
        val typed = (map["t"] as? JsonPrimitive)?.isString == true
        if (re != null && !typed) {
            val waiter = pending.remove(re) ?: return
            if (waiter.isCompleted) return
            if (map.isOk()) {
                waiter.complete(map)
            } else {
                val error = (map["error"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: "internal"
                val detail = (map["detail"] as? JsonPrimitive)?.takeIf { it.isString }?.content
                waiter.completeExceptionally(RemoteCommandException(error, detail))
            }
            return
        }
        eventFlow.emit(map)
        PtyFeed.eventOf(map)?.let { ptyFeedFlow.emit(it) }
    }

    private fun sendFrame(kind: Int, stream: Int, payload: ByteArray, claim: Boolean = false) {
        synchronized(sendLock) {
            if (closedSignal.isCompleted) return
            for (cipher in link.seal(kind, stream, payload, claim)) socket.sendBinary(cipher)
        }
    }

    suspend fun request(type: String, fields: JsonObject? = null, timeoutMillis: Long? = null): JsonObject {
        if (closedSignal.isCompleted) throw RemoteCommandException("offline")
        val id = "c" + counter.incrementAndGet().toString(36)
        val body = WireJson.encode(buildJsonObject {
            put("id", JsonPrimitive(id))
            put("t", JsonPrimitive(type))
            fields?.forEach { (key, value) -> put(key, value) }
        })
        if (body.size > MAX_JSON_BYTES) throw RemoteCommandException("invalid", "size")
        val waiter = CompletableDeferred<JsonObject>()
        pending[id] = waiter
        try {
            sendFrame(FrameKind.JSON, 0, body)
        } catch (error: CryptoException) {
            pending.remove(id)
            throw RemoteCommandException("internal")
        }
        if (closedSignal.isCompleted) {
            pending.remove(id)
            throw RemoteCommandException("offline")
        }
        val reply = withTimeoutOrNull(timeoutMillis ?: requestTimeoutMillis) { waiter.await() }
        if (reply == null) {
            pending.remove(id)
            throw RemoteCommandException("timeout")
        }
        return reply
    }

    fun send(message: JsonObject) {
        val body = WireJson.encode(message)
        if (body.size > MAX_JSON_BYTES) return
        sendFrame(FrameKind.JSON, 0, body)
    }

    fun sendPtyInput(stream: Int, bytes: ByteArray, claim: Boolean = false) {
        if (bytes.isEmpty()) return
        sendFrame(FrameKind.PTY_IN, stream, bytes, claim)
    }

    fun sendKeepalive() {
        if (closedSignal.isCompleted) return
        if (viaRelay) {
            socket.sendText("ping")
        } else {
            pingOutstanding = true
            pingAt = clock.nowMillis()
            sendFrame(FrameKind.PING, 0, ByteArray(0))
        }
    }

    suspend fun close(code: Int? = null) {
        socket.close(code)
        finish(socket.closeCode ?: code)
    }

    companion object {
        const val MAX_JSON_BYTES = 1 shl 20
        const val REQUEST_TIMEOUT_MILLIS = 10_000L
        private const val BUFFER = 256
    }
}

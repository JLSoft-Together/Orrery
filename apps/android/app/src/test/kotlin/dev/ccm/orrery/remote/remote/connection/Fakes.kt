package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.remote.discovery.LanDiscovery
import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.RelayToken
import dev.ccm.orrery.remote.remote.session.CryptoException
import dev.ccm.orrery.remote.remote.session.CryptoFailure
import dev.ccm.orrery.remote.remote.session.InboundFrame
import dev.ccm.orrery.remote.remote.session.SecureLink
import dev.ccm.orrery.remote.remote.session.SessionCrypto
import dev.ccm.orrery.remote.remote.session.SessionHandshaker
import dev.ccm.orrery.remote.remote.session.WireJson
import dev.ccm.orrery.remote.remote.session.stringOf
import dev.ccm.orrery.remote.remote.wire.FrameKind
import dev.ccm.orrery.remote.remote.wire.WireMessage
import dev.ccm.orrery.remote.remote.wire.WireSocket
import java.nio.ByteBuffer
import java.util.Base64
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.ReceiveChannel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.receiveAsFlow
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

const val FAKE_CLAIM_BIT = 0x80

fun fakeFrame(kind: Int, stream: Int, payload: ByteArray, claim: Boolean = false): ByteArray =
    ByteBuffer.allocate(5 + payload.size).put((if (claim) kind or FAKE_CLAIM_BIT else kind).toByte()).putInt(stream).put(payload).array()

class FakeLink : SecureLink {
    override var closed: Boolean = false

    override fun seal(kind: Int, stream: Int, payload: ByteArray, claim: Boolean): List<ByteArray> = listOf(fakeFrame(kind, stream, payload, claim))

    override fun open(ciphertext: ByteArray): InboundFrame {
        val buffer = ByteBuffer.wrap(ciphertext)
        val kind = buffer.get().toInt() and 0xff and FAKE_CLAIM_BIT.inv()
        return InboundFrame(kind, buffer.int, ciphertext.copyOfRange(5, ciphertext.size))
    }
}

object FakeCrypto : SessionCrypto {
    override fun sessionStart(privateKey: ByteArray, desktopKey: ByteArray, deviceId: String): SessionHandshaker = object : SessionHandshaker {
        override val msg1: ByteArray = "sess1".toByteArray()

        override fun finish(msg2: ByteArray): SecureLink {
            if (msg2.toString(Charsets.UTF_8) != "sess2") throw CryptoException(CryptoFailure.Crypto)
            return FakeLink()
        }
    }
}

fun json(vararg pairs: Pair<String, Any?>): JsonObject = buildJsonObject {
    for ((key, value) in pairs) {
        when (value) {
            null -> Unit
            is String -> put(key, JsonPrimitive(value))
            is Number -> put(key, JsonPrimitive(value))
            is Boolean -> put(key, JsonPrimitive(value))
            is JsonObject -> put(key, value)
            is List<*> -> put(key, JsonArray(value.map { it as JsonObject }))
            else -> error("unsupported $value")
        }
    }
}

class FakeServer(
    private val answerHandshake: Boolean = true,
    private val relayToken: String? = null,
    private val closeOnHandshake: Int? = null,
    private val dropOnHandshake: Boolean = false,
    var silent: Boolean = false,
) : WireSocket {
    private val inbound = Channel<WireMessage>(Channel.UNLIMITED)
    private var handshook = false
    private var code: Int? = null
    val commands = mutableListOf<JsonObject>()
    val ptyInput = mutableListOf<ByteArray>()
    val ptyClaims = mutableListOf<Boolean>()
    var hub = false
    private val ring = mutableMapOf<Int, MutableList<Byte>>()
    private val gone = mutableSetOf<Int>()
    val texts = mutableListOf<String>()
    var pingFrames = 0
    var closedByClient = false

    override val incoming: ReceiveChannel<WireMessage>
        get() = inbound

    override val closeCode: Int?
        get() = code

    override fun sendText(text: String) {
        texts += text
        if (text == "ping" && !silent) inbound.trySend(WireMessage.Text("pong"))
    }

    override fun sendBinary(data: ByteArray) {
        if (!handshook) {
            handshook = true
            if (closeOnHandshake != null || dropOnHandshake) return serverClose(closeOnHandshake)
            if (answerHandshake) inbound.trySend(WireMessage.Binary("sess2".toByteArray()))
            return
        }
        val frame = FakeLink().open(data)
        when (frame.kind) {
            FrameKind.JSON -> {
                val command = WireJson.decodeObject(frame.payload)!!
                commands += command
                if (!silent) answer(command)
            }
            FrameKind.PTY_IN -> {
                ptyInput += frame.payload
                ptyClaims += (data[0].toInt() and FAKE_CLAIM_BIT) != 0
                pushPty(frame.stream, "echo:".toByteArray() + frame.payload)
            }
            FrameKind.PING -> {
                pingFrames++
                if (!silent) inbound.trySend(WireMessage.Binary(fakeFrame(FrameKind.PING, 0, ByteArray(0))))
            }
        }
    }

    private fun answer(command: JsonObject) {
        val id = command.stringOf("id")
        when (command.stringOf("t")) {
            "hello" -> {
                pushJson(json("re" to id, "ok" to true, "name" to "Studio", "version" to "x", "minProto" to 1, "relayToken" to relayToken))
                pushJson(json("t" to "snapshot", "seq" to 1, "data" to json("terminals" to listOf(json("id" to "t1", "title" to "one")))))
            }
            "resync" -> {
                pushJson(json("re" to id, "ok" to true))
                pushJson(json("t" to "snapshot", "seq" to 1, "data" to json()))
            }
            "fail" -> pushJson(json("re" to id, "ok" to false, "error" to "denied", "detail" to "no"))
            "silent" -> Unit
            "pty.attach" -> if (hub) hubAttach(id, command) else pushJson(json("re" to id, "ok" to true))
            "pty.detach" -> {
                val stream = (command["stream"] as? JsonPrimitive)?.content?.toIntOrNull()
                if (hub && stream in gone) {
                    pushJson(json("re" to id, "ok" to false, "error" to "notFound"))
                } else {
                    pushJson(json("re" to id, "ok" to true))
                }
            }
            else -> pushJson(json("re" to id, "ok" to true))
        }
    }

    fun pushJson(value: JsonObject) {
        inbound.trySend(WireMessage.Binary(fakeFrame(FrameKind.JSON, 0, WireJson.encode(value))))
    }

    fun pushPty(stream: Int, bytes: ByteArray) {
        if (hub) ring.getOrPut(stream) { mutableListOf() }.addAll(bytes.toList())
        inbound.trySend(WireMessage.Binary(fakeFrame(FrameKind.PTY_OUT, stream, bytes)))
    }

    fun hubOverflow(stream: Int) {
        gone += stream
        pushJson(json("t" to "pty.overflow", "stream" to stream))
    }

    private fun hubAttach(id: String?, command: JsonObject) {
        val stream = (command["stream"] as JsonPrimitive).content.toInt()
        gone -= stream
        pushJson(json("re" to id, "ok" to true, "stream" to stream))
        pushJson(json("t" to "pty.ready", "stream" to stream, "cols" to 80, "rows" to 24))
        val kept = ring[stream]
        if (!kept.isNullOrEmpty()) inbound.trySend(WireMessage.Binary(fakeFrame(FrameKind.PTY_OUT, stream, kept.toByteArray())))
    }

    fun serverClose(closeCode: Int?) {
        code = closeCode
        inbound.close()
    }

    override suspend fun close(code: Int?) {
        closedByClient = true
        if (this.code == null) this.code = code
        inbound.close()
    }

    val helloCount: Int
        get() = commands.count { it.stringOf("t") == "hello" }
}

class FakeDiscovery(var endpoint: LanEndpoint? = null, var delayMillis: Long = 0) : LanDiscovery {
    var calls = 0

    override suspend fun find(machineId: String, timeoutMillis: Long): LanEndpoint? {
        calls++
        delay(if (endpoint == null) timeoutMillis else delayMillis)
        return endpoint
    }
}

class FakeNetwork : NetworkWatcher {
    val channel = Channel<String>(Channel.UNLIMITED)

    override fun changes(): Flow<String> = channel.receiveAsFlow()
}

class ConnectCall(val url: String, val at: Long) {
    val isLan: Boolean
        get() = url.startsWith("ws://")

    val isRelay: Boolean
        get() = url.startsWith("wss://")
}

class FakeNet(private val now: () -> Long) {
    val calls = mutableListOf<ConnectCall>()
    var lan: (String) -> WireSocket = { throw IllegalStateException("lan down") }
    var relay: (String) -> WireSocket = { throw IllegalStateException("relay down") }

    suspend fun connect(url: String, timeoutMillis: Long): WireSocket {
        calls += ConnectCall(url, now())
        return if (url.startsWith("ws://")) lan(url) else relay(url)
    }

    val relayCalls: List<ConnectCall>
        get() = calls.filter { it.isRelay }

    val lanCalls: List<ConnectCall>
        get() = calls.filter { it.isLan }
}

fun testMachine(
    id: String = "m1",
    lastHost: String? = "10.0.0.5",
    lastPort: Int? = 4320,
    relayUrl: String? = "https://relay.example",
    token: RelayToken? = null,
    revoked: Boolean = false,
) = Machine(
    id = id,
    name = "Studio",
    mkey = ByteArray(32) { 7 },
    pairedAt = 1,
    lastHost = lastHost,
    lastPort = lastPort,
    relayUrl = relayUrl,
    relayToken = token ?: RelayToken("tok-$id", 4_000_000_000),
    revoked = revoked,
)

fun makeTokenText(exp: Long): String {
    val bytes = ByteArray(3 + 8 + 32)
    "dev".toByteArray().copyInto(bytes)
    ByteBuffer.wrap(bytes, 3, 8).putLong(exp)
    return Base64.getUrlEncoder().encodeToString(bytes).replace("=", "")
}

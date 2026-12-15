package dev.ccm.orrery.remote.remote.pairing

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.core.time.SystemClock
import dev.ccm.orrery.remote.remote.connection.ConnectionConfig
import dev.ccm.orrery.remote.remote.connection.FakeLink
import dev.ccm.orrery.remote.remote.connection.fakeFrame
import dev.ccm.orrery.remote.remote.discovery.LanDiscovery
import dev.ccm.orrery.remote.remote.discovery.NoDiscovery
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.machines.KeyStore
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import dev.ccm.orrery.remote.remote.session.CryptoException
import dev.ccm.orrery.remote.remote.session.CryptoFailure
import dev.ccm.orrery.remote.remote.session.WireJson
import dev.ccm.orrery.remote.remote.wire.FrameKind
import dev.ccm.orrery.remote.remote.wire.WireConnector
import dev.ccm.orrery.remote.remote.wire.WireMessage
import dev.ccm.orrery.remote.remote.wire.WireSocket
import java.util.Base64
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.ReceiveChannel
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.Json

object FakePairCrypto : PairCrypto {
    fun qrText(
        machine: String = "machine-x",
        name: String = "Studio",
        host: String? = null,
        port: Int? = null,
        relay: String? = null,
        exp: Long = 4_000_000_000,
        mkey: ByteArray = ByteArray(32) { 7 },
        lan: List<String>? = null,
        pt: String? = null,
    ): String = buildJsonObject {
        put("machine", JsonPrimitive(machine))
        put("name", JsonPrimitive(name))
        put("host", host?.let { JsonPrimitive(it) } ?: JsonNull)
        put("port", port?.let { JsonPrimitive(it) } ?: JsonNull)
        put("relay", relay?.let { JsonPrimitive(it) } ?: JsonNull)
        put("exp", JsonPrimitive(exp))
        put("mkey", JsonPrimitive(Base64.getUrlEncoder().encodeToString(mkey)))
        put("lan", lan?.let { list -> JsonArray(list.map { JsonPrimitive(it) }) } ?: JsonNull)
        put("pt", pt?.let { JsonPrimitive(it) } ?: JsonNull)
    }.toString()

    private fun str(json: JsonObject, key: String): String? = (json[key] as? JsonPrimitive)?.takeIf { it.isString }?.content

    override fun decodeQr(text: String): QrData = try {
        val json = Json.parseToJsonElement(text).jsonObject
        QrData(
            machine = str(json, "machine")!!,
            name = str(json, "name")!!,
            host = str(json, "host"),
            port = (json["port"] as? JsonPrimitive)?.content?.toIntOrNull(),
            relay = str(json, "relay"),
            mkey = Base64.getUrlDecoder().decode(str(json, "mkey")!!),
            exp = json["exp"]!!.jsonPrimitive.long,
            lan = (json["lan"] as? JsonArray)?.map { endpointOf(it.jsonPrimitive.content)!! }.orEmpty(),
            ticket = str(json, "pt"),
        )
    } catch (error: Exception) {
        throw CryptoException(CryptoFailure.BadQr)
    }

    override fun pairStart(privateKey: ByteArray, qrText: String, deviceId: String, deviceName: String, nowSeconds: Long): PairHandshake {
        val qr = decodeQr(qrText)
        if (nowSeconds >= qr.exp) throw CryptoException(CryptoFailure.Expired)
        return object : PairHandshake {
            override val msg1: ByteArray = "pair1".toByteArray()

            override fun finish(msg2: ByteArray): PairResult {
                if (msg2.toString(Charsets.UTF_8) == "pair2:mismatch") throw CryptoException(CryptoFailure.KeyMismatch)
                return PairResult(qr.machine, qr.mkey, "pair3".toByteArray(), FakeLink())
            }
        }
    }
}

class FakePairServer(
    private val msg2: String = "pair2",
    private val verdict: JsonObject? = verdictOf("t" to "pair.ok", "name" to "Studio PC"),
    private val dropAfterMsg3: Boolean = false,
) : WireSocket {
    private val inbound = Channel<WireMessage>(Channel.UNLIMITED)
    val received = mutableListOf<String>()
    var closedByClient = false
    private var step = 0

    override val incoming: ReceiveChannel<WireMessage>
        get() = inbound

    override val closeCode: Int?
        get() = null

    override fun sendText(text: String) = Unit

    override fun sendBinary(data: ByteArray) {
        received += data.toString(Charsets.UTF_8)
        step++
        if (step == 1) {
            inbound.trySend(WireMessage.Binary(msg2.toByteArray()))
        } else if (step == 2) {
            if (dropAfterMsg3) {
                inbound.close()
                return
            }
            verdict?.let { inbound.trySend(WireMessage.Binary(fakeFrame(FrameKind.JSON, 0, WireJson.encode(it)))) }
        }
    }

    override suspend fun close(code: Int?) {
        closedByClient = true
        inbound.close()
    }
}

fun verdictOf(vararg pairs: Pair<String, Any>): JsonObject = buildJsonObject {
    for ((key, value) in pairs) {
        put(key, if (value is JsonObject) value else JsonPrimitive(value.toString()))
    }
}

class PairRig(
    open: suspend (String) -> WireSocket,
    discovery: LanDiscovery = NoDiscovery,
    pairLanBudgetMillis: Long = 200,
) {
    val kv = MemorySecureKv()
    val repo = MachineRepository(null, kv)
    val sockets = mutableListOf<String>()
    val routes = mutableListOf<LinkRoute>()
    val keys = KeyStore(kv, { ByteArray(32) { it.toByte() } })
    val pairing = Pairing(
        crypto = FakePairCrypto,
        connector = WireConnector { url, _ ->
            synchronized(sockets) { sockets += url }
            open(url)
        },
        keys = keys,
        machines = repo,
        deviceName = "Test phone",
        clock = SystemClock,
        discovery = discovery,
        config = ConnectionConfig(lanBudgetMillis = 20, pairLanBudgetMillis = pairLanBudgetMillis),
        confirmTimeoutMillis = 300,
    )

    suspend fun pair(text: String): Machine = pairing.pair(text) { routes += it }
}

suspend fun failureOf(block: suspend () -> Any?): PairFailure {
    try {
        block()
    } catch (error: PairException) {
        return error.failure
    }
    error("expected PairException")
}

fun refuse(): WireSocket = throw IllegalStateException("refused")

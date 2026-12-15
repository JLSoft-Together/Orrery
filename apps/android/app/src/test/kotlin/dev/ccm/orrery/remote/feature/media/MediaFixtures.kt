package dev.ccm.orrery.remote.feature.media

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.feature.media.data.MediaFeed
import dev.ccm.orrery.remote.feature.media.data.MediaSource
import dev.ccm.orrery.remote.feature.media.domain.DeskCall
import dev.ccm.orrery.remote.feature.media.domain.DeskFailure
import dev.ccm.orrery.remote.feature.media.domain.DeskReply
import dev.ccm.orrery.remote.feature.media.domain.ImageIo
import dev.ccm.orrery.remote.feature.media.domain.MediaPrefs
import dev.ccm.orrery.remote.feature.media.domain.Shrink
import dev.ccm.orrery.remote.feature.media.domain.SpeechEngine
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
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

fun pngBytes(w: Int, h: Int, extra: Int = 0): ByteArray {
    val head = byteArrayOf(0x89.toByte(), 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13) + "IHDR".toByteArray()
    val size = byteArrayOf((w shr 24).toByte(), (w shr 16).toByte(), (w shr 8).toByte(), w.toByte(), (h shr 24).toByte(), (h shr 16).toByte(), (h shr 8).toByte(), h.toByte())
    return head + size + ByteArray(extra) { 1 }
}

fun jpegBytes(w: Int, h: Int, extra: Int = 0): ByteArray =
    byteArrayOf(0xFF.toByte(), 0xD8.toByte(), 0xFF.toByte(), 0xE0.toByte(), 0, 4, 0, 0) +
        byteArrayOf(0xFF.toByte(), 0xC4.toByte(), 0, 4, 0, 0) +
        byteArrayOf(0xFF.toByte(), 0xC0.toByte(), 0, 11, 8, (h shr 8).toByte(), h.toByte(), (w shr 8).toByte(), w.toByte(), 1, 1, 0x11, 0) +
        ByteArray(extra) { 2 }

class FakeDesk : DeskCall {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    var failAt: Throwable? = null
    var failOn = -1
    val replies = mutableMapOf<String, DeskReply>()

    override suspend fun call(type: String, fields: JsonObject?, timeoutMillis: Long?): DeskReply {
        calls += type to fields
        if (type == "fs.put") {
            val seq = (fields!!["seq"] as JsonPrimitive).content.toInt()
            if (seq == failOn && failAt != null) throw failAt!!
            val last = (fields["last"] as JsonPrimitive).content == "true"
            return DeskReply(
                data = buildJsonObject {
                    put("ok", true)
                    if (last) {
                        put("done", true)
                        put("path", "D:\\proj\\.orrery\\inbox\\20260101-000000.jpg")
                        put("name", "20260101-000000.jpg")
                    } else {
                        put("done", false)
                        put("next", seq + 1)
                    }
                },
            )
        }
        return replies[type] ?: throw DeskFailure("denied")
    }

    fun of(type: String): List<JsonObject> = calls.filter { it.first == type }.map { it.second!! }
}

class FakeSpeechEngine : SpeechEngine {
    var initOk = true
    var permission = true
    var offline = false
    var throwOnListen = false
    var listens = 0
    var lastOnDevice = false
    var result: ((String, Boolean) -> Unit)? = null
    var status: ((String) -> Unit)? = null
    var stops = 0

    override suspend fun init(onError: (String) -> Unit, onStatus: (String) -> Unit): Boolean {
        status = onStatus
        return initOk
    }

    override suspend fun hasPermission(): Boolean = permission

    override suspend fun offlineFor(localeId: String): Boolean = offline

    override suspend fun listen(localeId: String, onDevice: Boolean, onResult: (String, Boolean) -> Unit) {
        if (throwOnListen) error("x")
        listens++
        lastOnDevice = onDevice
        result = onResult
    }

    override suspend fun stop() {
        stops++
        status?.invoke("done")
    }

    override suspend fun cancel() = Unit
}

class FakeImageIo(var bytes: ByteArray = jpegBytes(800, 600, 500), var readFails: Boolean = false) : ImageIo {
    val discarded = mutableListOf<String>()
    var gate: kotlinx.coroutines.CompletableDeferred<Unit>? = null
    override val shrink: Shrink = Shrink { _, _, _, _ -> ByteArray(10) }

    override suspend fun read(uri: String): ByteArray {
        gate?.await()
        if (readFails) error("boom")
        return bytes
    }

    override suspend fun discard(uri: String) {
        discarded += uri
    }
}

fun memPrefs() = MediaPrefs(MemorySecureKv())

val MEDIA_READY = LinkState(LinkStatus.Ready, LinkRoute.Lan)

fun mediaHello(role: String = "full", cap: Boolean = true): JsonObject = buildJsonObject {
    put("role", role)
    put("caps", JsonArray(if (cap) listOf(JsonPrimitive("fsput")) else emptyList()))
}

class FakeMediaCommands : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    var responder: (String, JsonObject?) -> CommandResult = { type, fields ->
        if (type == "fs.put") {
            val seq = (fields!!["seq"] as JsonPrimitive).content.toInt()
            val last = (fields["last"] as JsonPrimitive).content == "true"
            CommandResult.Ok(
                buildJsonObject {
                    put(
                        "data",
                        buildJsonObject {
                            put("ok", true)
                            if (last) {
                                put("done", true)
                                put("path", "/w/api/.orrery/inbox/a.jpg")
                                put("name", "a.jpg")
                            } else {
                                put("done", false)
                                put("next", seq + 1)
                            }
                        },
                    )
                },
            )
        } else {
            CommandResult.Ok(buildJsonObject { put("data", buildJsonObject { put("ok", true) }) })
        }
    }
    override var link: LinkState = MEDIA_READY

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return responder(type, fields)
    }

    fun of(type: String) = calls.filter { it.first == type }

    fun failWith(code: String, detail: String? = null) {
        responder = { _, _ -> CommandResult.Failed(CommandError(code, detail, null)) }
    }
}

class FakeMediaSource(role: String = "full", cap: Boolean = true) : MediaSource {
    val feed = MutableStateFlow(MediaFeed("Mac mini", MEDIA_READY, MachineView(hello = mediaHello(role, cap))))
    val fake = FakeMediaCommands()

    override fun feed(machineId: String): Flow<MediaFeed> = feed

    override fun commands(machineId: String): MachineCommands = fake
}

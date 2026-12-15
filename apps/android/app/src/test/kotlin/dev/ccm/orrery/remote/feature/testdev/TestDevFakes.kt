package dev.ccm.orrery.remote.feature.testdev

import dev.ccm.orrery.remote.feature.testdev.api.ActionAuth
import dev.ccm.orrery.remote.feature.testdev.data.TestDevSource
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevFailure
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevReply
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlin.io.encoding.Base64
import kotlin.io.encoding.ExperimentalEncodingApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

class FakeTestDevSource : TestDevSource {
    val calls = mutableListOf<Triple<String, JsonObject?, Long?>>()
    val handlers = HashMap<String, (JsonObject?) -> TestDevReply>()
    val bus = MutableSharedFlow<JsonObject>(extraBufferCapacity = 16)
    val view = MutableStateFlow(MachineView())

    override suspend fun call(machineId: String, type: String, fields: JsonObject?, timeoutMillis: Long?): TestDevReply {
        calls += Triple(type, fields, timeoutMillis)
        return handlers[type]?.invoke(fields) ?: TestDevReply.Done(buildJsonObject { })
    }

    override fun events(machineId: String): Flow<JsonObject> = bus

    override fun view(machineId: String): Flow<MachineView> = view

    fun on(type: String, handler: (JsonObject?) -> TestDevReply) {
        handlers[type] = handler
    }

    fun count(type: String) = calls.count { it.first == type }

    fun last(type: String) = calls.last { it.first == type }
}

class RecordingAuth(var allow: Boolean = true) : ActionAuth {
    var asked = 0

    override suspend fun authorize(): Boolean {
        asked++
        return allow
    }
}

fun devicesReply(full: Boolean = true, adb: Boolean = true, devices: JsonArray = defaultDevices(), apps: JsonArray = defaultApps()): TestDevReply =
    TestDevReply.Done(buildJsonObject { put("adb", adb); put("full", full); put("devices", devices); put("apps", apps) })

fun defaultDevices(): JsonArray = buildJsonArray {
    add(buildJsonObject { put("id", "d1"); put("name", "Pixel 8"); put("state", "device"); put("ready", true); put("emulator", false) })
    add(buildJsonObject { put("id", "d2"); put("name", "sdk_gphone"); put("state", "offline"); put("ready", false); put("emulator", true) })
}

fun defaultApps(): JsonArray = buildJsonArray {
    add(buildJsonObject { put("session", "s1"); put("pkg", "dev.app"); put("name", "Alpha"); put("variant", "debug"); put("install", true); put("cwd", "C:\\work\\alpha"); put("size", 1234) })
    add(buildJsonObject { put("session", "s2"); put("pkg", "dev.other"); put("name", ""); put("variant", ""); put("install", false); put("cwd", "") })
}

@OptIn(ExperimentalEncodingApi::class)
fun shotReply(bytes: ByteArray = fakeJpeg(), w: Int = 1080, h: Int = 2400): TestDevReply =
    TestDevReply.Done(buildJsonObject { put("jpeg", Base64.encode(bytes)); put("w", w); put("h", h) })

fun fakeJpeg(size: Int = 64): ByteArray = ByteArray(size) { 7 }.also {
    it[0] = 0xFF.toByte()
    it[1] = 0xD8.toByte()
    it[2] = 0xFF.toByte()
}

fun failure(code: String, detail: String? = null): Nothing = throw TestDevFailure(code, detail)

package dev.ccm.orrery.remote.feature.testdev.domain

import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import kotlin.io.encoding.Base64
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.put

const val TEST_DEV_CAP = "qadev"
const val MAX_SHOT_BYTES = 400 * 1024
const val SHOT_WAIT_MILLIS = 25_000L
const val ACT_WAIT_MILLIS = 70_000L

private fun JsonElement?.text(): String? = (this as? JsonPrimitive)?.takeIf { it.isString }?.content?.takeIf { it.isNotEmpty() }

private fun JsonElement?.flag(): Boolean = (this as? JsonPrimitive)?.takeIf { !it.isString }?.booleanOrNull == true

private fun JsonElement?.objects(): List<JsonObject> = (this as? JsonArray)?.mapNotNull { it as? JsonObject }.orEmpty()

enum class TestAction(val wire: String, val dangerous: Boolean = false, val needsApk: Boolean = false, val needsApp: Boolean = true) {
    Install("install", needsApk = true),
    Launch("launch"),
    Shot("shot", needsApp = false),
    Clear("clear", dangerous = true),
    Reinstall("reinstall", dangerous = true, needsApk = true),
}

data class TestDevice(val id: String, val name: String, val state: String, val ready: Boolean, val emulator: Boolean) {
    companion object {
        fun parseAll(raw: JsonElement?): List<TestDevice> = raw.objects().mapNotNull { m ->
            val id = m["id"].text() ?: return@mapNotNull null
            TestDevice(id, m["name"].text() ?: id, m["state"].text() ?: "offline", m["ready"].flag(), m["emulator"].flag())
        }
    }
}

data class TestApp(
    val session: String,
    val pkg: String,
    val name: String,
    val variant: String,
    val install: Boolean,
    val cwd: String,
    val size: Int? = null,
) {
    val label: String
        get() {
            val head = if (name.isEmpty()) pkg else "$name, $pkg"
            return if (variant.isEmpty()) head else "$head ($variant)"
        }

    companion object {
        fun parseAll(raw: JsonElement?): List<TestApp> = raw.objects().mapNotNull { m ->
            val session = m["session"].text() ?: return@mapNotNull null
            val pkg = m["pkg"].text() ?: return@mapNotNull null
            TestApp(session, pkg, m["name"].text().orEmpty(), m["variant"].text().orEmpty(), m["install"].flag(), m["cwd"].text().orEmpty(), (m["size"] as? JsonPrimitive)?.intOrNull)
        }
    }
}

data class TestDevView(val adb: Boolean, val full: Boolean, val devices: List<TestDevice>, val apps: List<TestApp>) {
    val defaultApp: TestApp?
        get() = apps.firstOrNull { it.install } ?: apps.firstOrNull()

    fun appFor(session: String?): TestApp? = apps.firstOrNull { it.session == session } ?: defaultApp

    companion object {
        val Empty = TestDevView(adb = false, full = false, devices = emptyList(), apps = emptyList())

        fun parse(raw: JsonElement?): TestDevView {
            val m = raw as? JsonObject ?: return Empty
            return TestDevView(m["adb"].flag(), m["full"].flag(), TestDevice.parseAll(m["devices"]), TestApp.parseAll(m["apps"]))
        }
    }
}

fun actionEnabled(action: TestAction, full: Boolean, device: TestDevice, app: TestApp?, busy: Boolean): Boolean {
    if (!full || !device.ready || busy) return false
    if (!action.needsApp) return true
    if (app == null) return false
    return !action.needsApk || app.install
}

fun actionFields(action: TestAction, device: TestDevice, app: TestApp?): JsonObject = buildJsonObject {
    put("device", device.id)
    if (action != TestAction.Shot) {
        put("action", action.wire)
        put("session", app?.session)
    }
}

class TestShot(val bytes: ByteArray, val width: Int, val height: Int, val atMillis: Long) {
    companion object {
        @OptIn(kotlin.io.encoding.ExperimentalEncodingApi::class)
        fun parse(raw: JsonElement?, nowMillis: Long): TestShot? {
            val m = raw as? JsonObject ?: return null
            val b64 = m["jpeg"].text() ?: return null
            val w = (m["w"] as? JsonPrimitive)?.intOrNull ?: return null
            val h = (m["h"] as? JsonPrimitive)?.intOrNull ?: return null
            if (w <= 0 || h <= 0) return null
            if (b64.length > MAX_SHOT_BYTES * 4 / 3 + 4) return null
            val bytes = try {
                Base64.decode(b64)
            } catch (error: IllegalArgumentException) {
                return null
            }
            if (bytes.size < 3 || bytes.size > MAX_SHOT_BYTES || bytes[0] != 0xFF.toByte() || bytes[1] != 0xD8.toByte()) return null
            return TestShot(bytes, w, h, nowMillis)
        }
    }
}

enum class TestError { NotConnected, NoApk, NoLauncher, Launch, Secure, Capture, Signature, Storage, Downgrade, Unauthorized, Adb, Other }

fun testErrorOf(code: String): TestError = when (code) {
    "not-connected", "offline" -> TestError.NotConnected
    "no-apk" -> TestError.NoApk
    "no-launcher" -> TestError.NoLauncher
    "launch-failed" -> TestError.Launch
    "secure" -> TestError.Secure
    "capture-failed" -> TestError.Capture
    "signature" -> TestError.Signature
    "storage" -> TestError.Storage
    "downgrade" -> TestError.Downgrade
    "unauthorized" -> TestError.Unauthorized
    "adb-missing" -> TestError.Adb
    else -> TestError.Other
}

private val clockFormat: DateTimeFormatter = DateTimeFormatter.ofPattern("HH:mm")

fun shotClock(millis: Long, zone: ZoneId = ZoneId.systemDefault()): String = clockFormat.withZone(zone).format(Instant.ofEpochMilli(millis))

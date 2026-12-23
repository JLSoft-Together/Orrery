package dev.ccm.orrery.remote.remote.session

import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

const val MAX_HELLO_VERSION = 16
const val HELLO_INFO_TIMEOUT_MILLIS = 3_000L

data class HelloInfo(
    val appVersion: String? = null,
    val appBuild: String? = null,
    val model: String? = null,
    val os: String? = null,
    val installId: String? = null,
) {
    fun toJson(): JsonObject = buildJsonObject {
        appVersion?.let { put("appVersion", JsonPrimitive(it)) }
        appBuild?.let { put("appBuild", JsonPrimitive(it)) }
        model?.let { put("model", JsonPrimitive(it)) }
        os?.let { put("os", JsonPrimitive(it)) }
        installId?.takeIf(::installIdOk)?.let { put("installId", JsonPrimitive(it)) }
    }

    companion object {
        val EMPTY = HelloInfo()
    }
}

private val installIdShape = Regex("[A-Za-z0-9_-]{8,64}")

fun installIdOk(id: String): Boolean = installIdShape.matches(id)

fun newInstallId(): String = java.util.UUID.randomUUID().toString()

private val controlChars =Regex("[\\u0000-\\u001f\\u007f]")

fun cleanHelloText(raw: String?, max: Int): String? {
    val text = raw.orEmpty().replace(controlChars, "").trim()
    if (text.isEmpty() || text.codePointCount(0, text.length) > max) return null
    return text
}

fun androidOsLabel(release: String?): String? = cleanHelloText(release, MAX_HELLO_VERSION)?.let { "Android $it" }

fun interface HelloInfoSource {
    suspend fun load(): HelloInfo
}

class CachedHelloInfo(
    private val read: suspend () -> HelloInfo,
    private val timeoutMillis: Long = HELLO_INFO_TIMEOUT_MILLIS,
) : HelloInfoSource {
    private val lock = Mutex()
    private var loaded: HelloInfo? = null

    override suspend fun load(): HelloInfo = lock.withLock {
        loaded ?: (withTimeoutOrNull(timeoutMillis) { read() } ?: HelloInfo.EMPTY).also { loaded = it }
    }
}

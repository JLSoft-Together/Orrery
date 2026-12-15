package dev.ccm.orrery.remote.feature.apkinstall.domain

import java.net.URI
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.longOrNull

const val APK_MAX_BYTES = 1L shl 30
const val APK_MAX_URLS = 3
const val APK_TEXT_MAX = 80
const val APK_VERSION_MAX = 40
const val APK_NOTES_MAX = 240
private val shaPattern = Regex("^[0-9a-f]{64}$")
private val ticketPattern = Regex("^[A-Za-z0-9_-]{16,64}$")

fun isPrivateLanHost(host: String): Boolean {
    val parts = host.split('.')
    if (parts.size != 4) return false
    val n = parts.map { p -> p.toIntOrNull()?.takeIf { it in 0..255 && p == it.toString() } ?: return false }
    return n[0] == 10 || (n[0] == 172 && n[1] in 16..31) || (n[0] == 192 && n[1] == 168)
}

fun lanUrl(raw: JsonElement?): String? {
    val text = (raw as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return null
    if (text.length > 300) return null
    val uri = try {
        URI(text)
    } catch (e: Exception) {
        return null
    }
    if (uri.scheme != "http" || uri.host == null || !isPrivateLanHost(uri.host)) return null
    if (uri.port !in 1..65535 || uri.userInfo != null) return null
    return uri.toString()
}

fun cleanText(raw: JsonElement?, max: Int = APK_TEXT_MAX): String {
    val text = (raw as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return ""
    val sb = StringBuilder()
    text.codePoints().forEach { cp -> if (cp < 0x20 || cp == 0x7f) sb.append(' ') else sb.appendCodePoint(cp) }
    val t = sb.toString().trim()
    return if (t.codePointCount(0, t.length) <= max) t else t.substring(0, t.offsetByCodePoints(0, max))
}

data class ApkOffer(
    val urls: List<String>,
    val size: Long,
    val sha256: String,
    val exp: Long,
    val app: String = "",
    val variant: String = "",
    val machine: String? = null,
    val ticket: String? = null,
    val version: String = "",
    val notes: String = "",
) {
    fun expiredAt(nowMillis: Long, graceMillis: Long = 0): Boolean = nowMillis / 1000 > exp + graceMillis / 1000

    fun toJson(): JsonObject = buildJsonObject {
        put("urls", buildJsonArray { urls.forEach { add(JsonPrimitive(it)) } })
        put("size", JsonPrimitive(size))
        put("sha256", JsonPrimitive(sha256))
        put("app", JsonPrimitive(app))
        put("variant", JsonPrimitive(variant))
        put("exp", JsonPrimitive(exp))
        ticket?.let { put("ticket", JsonPrimitive(it)) }
        if (version.isNotEmpty()) put("version", JsonPrimitive(version))
        if (notes.isNotEmpty()) put("notes", JsonPrimitive(notes))
    }

    companion object {
        private fun num(el: JsonElement?): Long? = (el as? JsonPrimitive)?.takeIf { !it.isString }?.longOrNull

        fun parse(raw: String?, machine: String? = null): ApkOffer? {
            if (raw == null) return null
            return parse(
                try {
                    Json.parseToJsonElement(raw)
                } catch (e: Exception) {
                    return null
                },
                machine,
            )
        }

        fun parse(raw: JsonElement?, machine: String? = null): ApkOffer? {
            val obj = raw as? JsonObject ?: return null
            val size = num(obj["size"]) ?: return null
            val sha = (obj["sha256"] as? JsonPrimitive)?.takeIf { it.isString }?.content ?: return null
            val exp = num(obj["exp"]) ?: return null
            if (size < 1 || size > APK_MAX_BYTES || !shaPattern.matches(sha) || exp <= 0) return null
            val urls = mutableListOf<String>()
            val list = (obj["urls"] as? JsonArray).orEmpty()
            for (item in listOfNotNull(obj["url"]) + list) {
                val url = lanUrl(item) ?: continue
                if (url in urls) continue
                urls += url
                if (urls.size == APK_MAX_URLS) break
            }
            val ticket = (obj["ticket"] as? JsonPrimitive)?.takeIf { it.isString && ticketPattern.matches(it.content) }?.content
            if (urls.isEmpty() && ticket == null) return null
            return ApkOffer(
                urls = urls,
                size = size,
                sha256 = sha,
                exp = exp,
                app = cleanText(obj["app"]),
                variant = cleanText(obj["variant"]),
                machine = machine,
                ticket = ticket,
                version = cleanText(obj["version"], APK_VERSION_MAX),
                notes = cleanText(obj["notes"], APK_NOTES_MAX),
            )
        }
    }
}

enum class ApkError { Invalid, Expired, Lan, Relay, Interrupted, Space, Size, Sha, Permission, InstallFailed }

class ApkFailure(val error: ApkError) : Exception(error.name)

enum class ApkPhase { Idle, Downloading, Verifying, Installing, Started, NeedPermission, Failed }

enum class ApkRoute { Wifi, Relay }

data class ApkInstallState(val phase: ApkPhase, val received: Long = 0, val total: Long = 0, val error: ApkError? = null) {
    val fraction: Float? get() = if (total <= 0) null else (received.toFloat() / total).coerceIn(0f, 1f)

    val busy: Boolean get() = phase == ApkPhase.Downloading || phase == ApkPhase.Verifying || phase == ApkPhase.Installing
}

fun relayErrorOf(code: String): ApkError = when (code) {
    "invalid", "expired", "used" -> ApkError.Expired
    "offline" -> ApkError.Relay
    else -> ApkError.Interrupted
}

val expiredStatuses = setOf(401, 403, 404, 410)

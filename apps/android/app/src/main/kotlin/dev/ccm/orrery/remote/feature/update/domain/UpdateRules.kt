package dev.ccm.orrery.remote.feature.update.domain

import java.net.URI
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.longOrNull

const val UPDATE_REPO = "JLSoft-Together/Orrery"
const val UPDATE_FEED_URL = "https://api.github.com/repos/$UPDATE_REPO/releases/latest"
const val UPDATE_PAGE_URL = "https://github.com/$UPDATE_REPO/releases/latest"
const val UPDATE_EVERY_MILLIS = 12L * 3_600_000L
const val UPDATE_APK_MAX_BYTES = 1L shl 30
const val UPDATE_NOTES_MAX_CHARS = 600
const val UPDATE_NOTES_MAX_LINES = 8
const val UPDATE_PENDING_MAX_MILLIS = 24L * 3_600_000L

const val UPDATE_FOUND_KEY = "update.found.v1"
const val UPDATE_PENDING_KEY = "update.pending.v1"
const val UPDATE_INSTALLED_KEY = "update.installed.v1"
const val UPDATE_DISMISSED_KEY = "update.dismissed.v1"

private val versionPattern = Regex("^v?([0-9]{1,6})\\.([0-9]{1,6})(?:\\.([0-9]{1,6}))?(?:[-+].*)?$")
private val digestPattern = Regex("^sha256:([0-9a-fA-F]{64})$")
private val apkName = Regex("^Orrery-Remote-.+\\.apk$")

fun parseSemver(raw: String): List<Int>? {
    val m = versionPattern.matchEntire(raw.trim()) ?: return null
    return listOf(m.groupValues[1].toInt(), m.groupValues[2].toInt(), m.groupValues[3].toIntOrNull() ?: 0)
}

fun cleanVersion(raw: String): String? = parseSemver(raw)?.joinToString(".")

fun compareVersions(a: String, b: String): Int {
    val x = parseSemver(a) ?: return 0
    val y = parseSemver(b) ?: return 0
    for (i in 0 until 3) if (x[i] != y[i]) return if (x[i] < y[i]) -1 else 1
    return 0
}

fun isNewerVersion(latest: String, current: String): Boolean =
    parseSemver(latest) != null && parseSemver(current) != null && compareVersions(latest, current) > 0

private fun uriOf(raw: String): URI? = try {
    URI(raw)
} catch (error: Exception) {
    null
}

fun isAllowedDownload(raw: String): Boolean {
    val uri = uriOf(raw) ?: return false
    if (uri.scheme != "https" || uri.userInfo != null) return false
    val host = uri.host ?: return false
    return host == "github.com" || host.endsWith(".githubusercontent.com")
}

private fun isReleasePage(raw: String): Boolean {
    val uri = uriOf(raw) ?: return false
    return uri.scheme == "https" && uri.host == "github.com"
}

fun parseDigest(raw: String?): String? = raw?.let { digestPattern.matchEntire(it.trim())?.groupValues?.get(1)?.lowercase() }

data class ReleaseApk(val name: String, val size: Long, val url: String, val sha256: String?) {
    val installable: Boolean get() = sha256 != null
}

data class ReleaseInfo(val version: String, val notes: String, val page: String, val apk: ReleaseApk?)

fun shortNotes(body: String): String {
    val lines = ArrayList<String>()
    for (raw in body.split(Regex("\\r?\\n"))) {
        val line = raw.replace(Regex("^\\s{0,3}#{1,6}\\s*"), "").replace("**", "").replace("`", "").trim()
        if (line.isEmpty()) continue
        lines += line
        if (lines.size == UPDATE_NOTES_MAX_LINES) break
    }
    val text = lines.joinToString("\n")
    val points = text.codePointCount(0, text.length)
    if (points <= UPDATE_NOTES_MAX_CHARS) return text
    return text.substring(0, text.offsetByCodePoints(0, UPDATE_NOTES_MAX_CHARS)).trimEnd() + "..."
}

private fun str(el: JsonElement?): String? = (el as? JsonPrimitive)?.takeIf { it.isString }?.content

private fun whole(el: JsonElement?): Long? = (el as? JsonPrimitive)?.takeIf { !it.isString }?.longOrNull

fun pickApk(assets: JsonElement?, version: String): ReleaseApk? {
    val list = assets as? JsonArray ?: return null
    val exact = "Orrery-Remote-$version.apk"
    var loose: ReleaseApk? = null
    for (raw in list) {
        val obj = raw as? JsonObject ?: continue
        val name = str(obj["name"]) ?: continue
        val url = str(obj["browser_download_url"]) ?: continue
        val size = whole(obj["size"]) ?: continue
        if (size < 1 || size > UPDATE_APK_MAX_BYTES || !isAllowedDownload(url)) continue
        if (!apkName.matches(name)) continue
        val apk = ReleaseApk(name, size, url, parseDigest(str(obj["digest"])))
        if (name == exact) return apk
        if (loose == null) loose = apk
    }
    return loose
}

fun parseRelease(json: JsonElement?): ReleaseInfo? {
    val obj = json as? JsonObject ?: return null
    if ((obj["draft"] as? JsonPrimitive)?.booleanOrNull == true || (obj["prerelease"] as? JsonPrimitive)?.booleanOrNull == true) return null
    val version = str(obj["tag_name"])?.let(::cleanVersion) ?: return null
    val html = str(obj["html_url"])
    val page = if (html != null && isReleasePage(html)) html else UPDATE_PAGE_URL
    return ReleaseInfo(version, str(obj["body"])?.let(::shortNotes).orEmpty(), page, pickApk(obj["assets"], version))
}

fun updateCheckKey(currentVersion: String): String = "update.lastCheck.v1.$currentVersion"

fun shouldCheck(nowMillis: Long, lastMillis: Long?, everyMillis: Long = UPDATE_EVERY_MILLIS): Boolean {
    if (lastMillis == null) return true
    val gap = nowMillis - lastMillis
    return gap < 0 || gap >= everyMillis
}

fun effectiveVersion(current: String, installed: String?): String =
    if (installed != null && isNewerVersion(installed, current)) cleanVersion(installed) ?: current else current

data class InstallMark(val version: String, val sha256: String, val at: Long) {
    fun encode(): String = buildJsonObject {
        put("v", JsonPrimitive(version))
        put("sha", JsonPrimitive(sha256))
        put("at", JsonPrimitive(at))
    }.toString()

    companion object {
        fun decode(raw: String?): InstallMark? {
            if (raw == null) return null
            val obj = try {
                Json.parseToJsonElement(raw) as? JsonObject
            } catch (error: Exception) {
                null
            } ?: return null
            val v = str(obj["v"]) ?: return null
            val sha = str(obj["sha"]) ?: return null
            val at = whole(obj["at"]) ?: return null
            return InstallMark(v, sha, at)
        }
    }
}

data class MarkState(val installed: InstallMark? = null, val pending: InstallMark? = null)

fun settleMarks(installed: InstallMark?, pending: InstallMark?, updateTime: Long?, now: Long): MarkState {
    if (pending == null) return MarkState(installed)
    if (updateTime != null && updateTime >= pending.at) {
        val keep = installed != null && !isNewerVersion(pending.version, installed.version)
        return MarkState(if (keep) installed else pending)
    }
    val age = now - pending.at
    if (age < 0 || age > UPDATE_PENDING_MAX_MILLIS) return MarkState(installed)
    return MarkState(installed, pending)
}

fun releaseToJsonString(r: ReleaseInfo): String = buildJsonObject {
    put("version", JsonPrimitive(r.version))
    put("notes", JsonPrimitive(r.notes))
    put("page", JsonPrimitive(r.page))
    put(
        "apk",
        r.apk?.let { a ->
            buildJsonObject {
                put("name", JsonPrimitive(a.name))
                put("size", JsonPrimitive(a.size))
                put("url", JsonPrimitive(a.url))
                put("sha256", a.sha256?.let { JsonPrimitive(it) } ?: JsonNull)
            }
        } ?: JsonNull,
    )
}.toString()

fun releaseFromJson(raw: String?): ReleaseInfo? {
    if (raw == null) return null
    val obj = try {
        Json.parseToJsonElement(raw) as? JsonObject
    } catch (error: Exception) {
        null
    } ?: return null
    val version = str(obj["version"])?.takeIf { cleanVersion(it) != null } ?: return null
    val notes = str(obj["notes"]) ?: return null
    val page = str(obj["page"])?.takeIf(::isReleasePage) ?: return null
    var apk: ReleaseApk? = null
    (obj["apk"] as? JsonObject)?.let { a ->
        val name = str(a["name"])
        val size = whole(a["size"])
        val url = str(a["url"])
        val shaRaw = (a["sha256"] as? JsonPrimitive)?.takeIf { it.isString }?.content
        val shaOk = a["sha256"] == null || a["sha256"] is JsonNull || (shaRaw != null && parseDigest("sha256:$shaRaw") != null)
        if (name != null && size != null && size in 1..UPDATE_APK_MAX_BYTES && url != null && isAllowedDownload(url) && shaOk) {
            apk = ReleaseApk(name, size, url, shaRaw)
        }
    }
    return ReleaseInfo(version, notes, page, apk)
}

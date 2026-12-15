package dev.ccm.orrery.remote.feature.push.domain

import kotlin.coroutines.cancellation.CancellationException
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

const val PUSH_SEAL_VERSION = "2"
const val PUSH_SEAL_LEVEL = 2
const val PUSH_SEAL_MAX = 4096

data class SealedNotice(
    val title: String,
    val body: String,
    val pane: String? = null,
    val menu: PushMenu? = null,
    val labels: List<String> = emptyList(),
    val apk: String? = null,
)

fun interface SealOpener {
    fun open(privateKey: ByteArray, desktopKey: ByteArray, machine: String, kind: String, sealed: String): ByteArray?
}

class PushKeys(
    val own: suspend () -> ByteArray?,
    val machine: suspend (String) -> ByteArray?,
    val label: suspend (String) -> String? = { null },
)

fun parseSealed(plain: ByteArray): SealedNotice? {
    val value = try {
        Json.parseToJsonElement(plain.decodeToString()) as? JsonObject
    } catch (error: Exception) {
        null
    } ?: return null
    fun str(name: String): String? = (value[name] as? JsonPrimitive)?.takeIf { it.isString }?.content
    val title = str("t") ?: return null
    val body = str("b") ?: return null
    if (title.isEmpty()) return null
    val paneRaw = value["p"]
    val pane = when {
        paneRaw == null || paneRaw is JsonNull -> null
        else -> str("p")?.takeIf { pushPanePattern.matches(it) } ?: return null
    }
    val wl = value["wl"] as? JsonArray
    val labels = if (wl == null) emptyList() else parseWaitingLabels(JsonArray(wl.filter { it is JsonPrimitive && it.isString }).toString())
    val apk = value["apk"]?.takeIf { it is JsonObject }?.toString()
    return SealedNotice(title, body, pane, parsePushMenu(value["menu"]), labels, apk)
}

fun openSeal(opener: SealOpener, privateKey: ByteArray, desktop: ByteArray, machine: String, kind: String, sealed: String): SealedNotice? {
    if (privateKey.size != 32 || desktop.size != 32 || sealed.length > PUSH_SEAL_MAX) return null
    val plain = try {
        opener.open(privateKey, desktop, machine, kind, sealed)
    } catch (error: Exception) {
        null
    } ?: return null
    return parseSealed(plain)
}

suspend fun pushNotice(data: Map<String, String>, keys: PushKeys, opener: SealOpener, texts: PushTexts): PushNotice {
    val fixed = fixedPushNotice(data, texts)
    val machine = fixed.machine ?: return fixed
    val kind = data["k"] ?: return fixed
    val sealed = data["e"] ?: return fixed
    if (data["v"] != PUSH_SEAL_VERSION) return fixed
    val (own, desktop) = try {
        val d = keys.machine(machine)
        (if (d == null) null else keys.own()) to d
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        null to null
    }
    if (own == null || desktop == null) return fixed
    val open = openSeal(opener, own, desktop, machine, kind, sealed) ?: return fixed
    val label = try {
        keys.label(machine)
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        null
    }
    return PushNotice(
        machine = machine,
        kind = fixed.kind,
        title = if (label.isNullOrEmpty()) open.title else texts.titleWithMachine(label, open.title),
        body = open.body,
        sealed = true,
        pane = open.pane,
        menu = if (fixed.kind in menuKinds) open.menu else null,
        startedAt = fixed.startedAt,
        labels = open.labels,
        apk = if (fixed.kind == "apk") open.apk else null,
    )
}

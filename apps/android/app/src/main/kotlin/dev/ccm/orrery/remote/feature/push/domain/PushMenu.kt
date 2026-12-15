package dev.ccm.orrery.remote.feature.push.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull

const val PUSH_MENU_MAX = 3
const val PUSH_MENU_LABEL_MAX = 24
const val MENU_ACTION_PREFIX = "menu:"
const val OPEN_ACTION_ID = "open"
const val STOP_ACTION_ID = "stop"
const val INSTALL_ACTION_ID = "install"
const val STOPPED_KIND = "stopped"
val pushSigPattern = Regex("^[A-Za-z0-9_-]{1,64}$")

data class PushMenuItem(val index: Int, val label: String)

data class PushMenu(val sig: String, val items: List<PushMenuItem>)

private fun dropped(cp: Int): Boolean = cp < 0x20 || cp == 0x7f || cp in 0x202a..0x202e || cp in 0x2066..0x2069

fun cutCodePoints(text: String, max: Int): String {
    if (text.codePointCount(0, text.length) <= max) return text
    return text.substring(0, text.offsetByCodePoints(0, max))
}

fun cutMenuLabel(text: String): String {
    val sb = StringBuilder()
    text.codePoints().forEach { cp -> if (dropped(cp)) sb.append(' ') else sb.appendCodePoint(cp) }
    return cutCodePoints(sb.toString().replace(Regex("\\s+"), " ").trim(), PUSH_MENU_LABEL_MAX)
}

fun parsePushMenu(raw: JsonElement?): PushMenu? {
    val obj = raw as? JsonObject ?: return null
    val sig = (obj["sig"] as? JsonPrimitive)?.takeIf { it.isString }?.contentOrNull ?: return null
    val items = obj["items"] as? JsonArray ?: return null
    if (!pushSigPattern.matches(sig)) return null
    val seen = mutableSetOf<Int>()
    val out = mutableListOf<PushMenuItem>()
    for (item in items) {
        val o = item as? JsonObject ?: continue
        val indexPrim = o["index"] as? JsonPrimitive ?: continue
        if (indexPrim.isString) continue
        val index = indexPrim.intOrNull ?: continue
        val label = (o["label"] as? JsonPrimitive)?.takeIf { it.isString }?.contentOrNull ?: continue
        if (index !in 1..99) continue
        val cut = cutMenuLabel(label)
        if (cut.isEmpty() || !seen.add(index)) continue
        out += PushMenuItem(index, cut)
        if (out.size == PUSH_MENU_MAX) break
    }
    return if (out.isEmpty()) null else PushMenu(sig, out)
}

fun menuActionId(index: Int): String = "$MENU_ACTION_PREFIX$index"

fun menuActionIndex(actionId: String?): Int? {
    if (actionId == null || !actionId.startsWith(MENU_ACTION_PREFIX)) return null
    return actionId.removePrefix(MENU_ACTION_PREFIX).toIntOrNull()?.takeIf { it in 1..99 }
}

fun tapDataWithAction(data: Map<String, String>, actionId: String?): Map<String, String> {
    val index = menuActionIndex(actionId) ?: return data
    val sig = data["sig"]
    if (sig == null || !pushSigPattern.matches(sig)) return data
    return data + mapOf("a" to "menu", "i" to "$index")
}

fun tapDataWithStop(data: Map<String, String>, actionId: String?): Map<String, String> =
    if (actionId == STOP_ACTION_ID && data["p"] != null) data + ("a" to STOP_ACTION_ID) else data

fun tapDataWithInstall(data: Map<String, String>, actionId: String?): Map<String, String> =
    if (actionId == INSTALL_ACTION_ID) data + ("a" to INSTALL_ACTION_ID) else data

fun tapDataFor(data: Map<String, String>, actionId: String?): Map<String, String> =
    tapDataWithStop(tapDataWithInstall(tapDataWithAction(data, actionId), actionId), actionId)

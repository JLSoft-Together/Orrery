package dev.ccm.orrery.remote.feature.deeplink.domain

import java.net.URLDecoder

const val LINK_SCHEME = "orrery-remote"
const val RELAY_LINK_HOST = "orrery-relay.jinvu.workers.dev"
const val LINK_DEDUPE_MILLIS = 2_000L
const val LINK_WAIT_MILLIS = 20_000L

private val machinePattern = Regex("^[A-Za-z0-9_-]{1,128}$")
private val sigPattern = Regex("^[A-Za-z0-9_-]{1,64}$")
private val panePattern = Regex("^[A-Za-z0-9_.:-]{1,128}$")

sealed interface DeepLink {
    data object Sleep : DeepLink

    data class Machine(val machineId: String) : DeepLink

    data class Queue(val machineId: String) : DeepLink

    data class TestDev(val machineId: String) : DeepLink

    data class Pane(val machineId: String, val paneKey: String, val action: PaneAction = PaneAction.Open) : DeepLink
}

sealed interface PaneAction {
    data object Open : PaneAction

    data object Stop : PaneAction

    data class Menu(val sig: String, val index: Int) : PaneAction
}

val DeepLink.machineId: String?
    get() = when (this) {
        DeepLink.Sleep -> null
        is DeepLink.Machine -> machineId
        is DeepLink.Queue -> machineId
        is DeepLink.TestDev -> machineId
        is DeepLink.Pane -> machineId
    }

fun parseDeepLink(raw: String): DeepLink? {
    val sep = raw.indexOf("://")
    if (sep <= 0) return null
    val scheme = raw.substring(0, sep).lowercase()
    val rest = raw.substring(sep + 3).substringBefore('#')
    val authorityEnd = rest.indexOfFirst { it == '/' || it == '?' }.let { if (it < 0) rest.length else it }
    val host = rest.substring(0, authorityEnd).lowercase()
    val afterHost = rest.substring(authorityEnd)
    val path = afterHost.substringBefore('?')
    val query = if (afterHost.contains('?')) afterHost.substringAfter('?') else ""
    val parts = path.split('/').filter { it.isNotEmpty() }.map { decode(it) ?: return null }
    return when {
        scheme == LINK_SCHEME && host == "sleep" -> DeepLink.Sleep
        scheme == LINK_SCHEME && host == "m" -> parseMachine(parts, queryOf(query))
        scheme == "https" && host == RELAY_LINK_HOST -> parseRelay(parts)
        else -> null
    }
}

private fun parseMachine(parts: List<String>, query: Map<String, String>): DeepLink? {
    val machine = parts.firstOrNull()?.takeIf { machinePattern.matches(it) } ?: return null
    if (parts.size == 1) return DeepLink.Machine(machine)
    if (parts.size == 2 && parts[1] == "queue") return DeepLink.Queue(machine)
    if (parts.size == 2 && parts[1] == "testdev") return DeepLink.TestDev(machine)
    if (parts.size != 3 || parts[1] != "p") return null
    val pane = parts[2].takeIf { panePattern.matches(it) } ?: return null
    if (query["stop"] == "1") return DeepLink.Pane(machine, pane, PaneAction.Stop)
    val sig = query["menu"]
    val index = query["i"]?.toIntOrNull()
    if (sig == null || !sigPattern.matches(sig) || index == null || index !in 1..99) return DeepLink.Pane(machine, pane)
    return DeepLink.Pane(machine, pane, PaneAction.Menu(sig, index))
}

private fun parseRelay(parts: List<String>): DeepLink? {
    if (parts.size != 3 || parts[0] != "o") return null
    val machine = parts[1].takeIf { machinePattern.matches(it) } ?: return null
    val pane = parts[2].takeIf { panePattern.matches(it) } ?: return null
    return DeepLink.Pane(machine, pane)
}

private fun queryOf(query: String): Map<String, String> {
    val out = HashMap<String, String>()
    for (pair in query.split('&')) {
        if (pair.isEmpty()) continue
        val key = decode(pair.substringBefore('=')) ?: continue
        val value = decode(pair.substringAfter('=', "")) ?: continue
        out.putIfAbsent(key, value)
    }
    return out
}

private fun decode(value: String): String? = try {
    URLDecoder.decode(value.replace("+", "%2B"), "UTF-8")
} catch (error: IllegalArgumentException) {
    null
}

class LinkDedupe(private val nowMillis: () -> Long, private val window: Long = LINK_DEDUPE_MILLIS) {
    private var last: DeepLink? = null
    private var lastAt = 0L

    fun accept(link: DeepLink): Boolean {
        val now = nowMillis()
        if (link == last && now - lastAt < window) return false
        last = link
        lastAt = now
        return true
    }
}

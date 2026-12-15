package dev.ccm.orrery.remote.feature.pairing.domain

import java.net.URLDecoder

object PairLinkParser {
    const val SCHEME = "orrery-remote"
    const val HOST = "pair"
    const val MAX_BYTES = 640

    fun parse(link: String): String? {
        val sep = link.indexOf("://")
        if (sep <= 0 || !link.substring(0, sep).equals(SCHEME, ignoreCase = true)) return null
        val rest = link.substring(sep + 3)
        val end = rest.indexOfFirst { it == '/' || it == '?' || it == '#' }.let { if (it < 0) rest.length else it }
        if (!rest.substring(0, end).equals(HOST, ignoreCase = true)) return null
        val queryStart = rest.indexOf('?')
        if (queryStart < 0) return null
        val query = rest.substring(queryStart + 1).substringBefore('#')
        val raw = query.split('&').firstOrNull { it.substringBefore('=') == "q" && it.contains('=') }?.substringAfter('=') ?: return null
        val q = try {
            URLDecoder.decode(raw, "UTF-8")
        } catch (error: IllegalArgumentException) {
            return null
        }
        if (q.isEmpty()) return null
        if (q.toByteArray(Charsets.UTF_8).size > MAX_BYTES) return null
        if (q.any { it.code < 0x20 || it.code == 0x7f }) return null
        return q
    }
}

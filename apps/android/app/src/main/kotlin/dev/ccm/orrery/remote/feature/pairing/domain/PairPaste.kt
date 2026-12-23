package dev.ccm.orrery.remote.feature.pairing.domain

object PairPaste {
    private const val MARK = "${PairLinkParser.SCHEME}://"
    private const val STOP = "\"'<>()[]"

    fun parse(text: String): String? {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return null
        val start = trimmed.indexOf(MARK, ignoreCase = true)
        if (start >= 0) {
            var end = start
            while (end < trimmed.length && !trimmed[end].isWhitespace() && trimmed[end] !in STOP) end++
            return PairLinkParser.parse(trimmed.substring(start, end))
        }
        if (trimmed.contains("://")) return null
        if (trimmed.any { it.isWhitespace() || it.code < 0x20 || it.code == 0x7f }) return null
        if (trimmed.toByteArray(Charsets.UTF_8).size > PairLinkParser.MAX_BYTES) return null
        return trimmed
    }
}

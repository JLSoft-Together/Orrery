package dev.ccm.orrery.remote.feature.terminal.domain

object ImeDiff {
    const val SENTINEL = "  "
    private const val BACKSPACE = "\u007f"

    const val MAX_BUFFER = 256

    fun bytesFor(text: String, composing: Boolean): String? = diff(SENTINEL, text, composing)

    fun diff(old: String, text: String, composing: Boolean): String? {
        if (composing) return null
        if (text == old) return null
        var common = 0
        val limit = minOf(text.length, old.length)
        while (common < limit && text[common] == old[common]) common++
        if (common > 0 && Character.isHighSurrogate(old[common - 1])) common--
        val removed = old.substring(common)
        val deleted = removed.codePointCount(0, removed.length)
        val inserted = text.substring(common).replace("\r\n", "\r").replace('\n', '\r')
        return BACKSPACE.repeat(deleted) + inserted
    }

    fun needsReset(text: String): Boolean = text.length < SENTINEL.length || text.length > MAX_BUFFER
}

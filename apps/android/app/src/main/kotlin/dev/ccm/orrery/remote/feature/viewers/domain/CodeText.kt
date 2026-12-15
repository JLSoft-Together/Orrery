package dev.ccm.orrery.remote.feature.viewers.domain

class CodeText(val lines: List<TokenLine>) {
    val lowered: Array<String> = Array(lines.size) { lineText(lines[it]).lowercase() }

    val longest: Int = lowered.maxOfOrNull { it.length } ?: 0

    val size: Int
        get() = lines.size

    fun hits(query: String): List<Int> {
        val needle = query.lowercase()
        if (needle.isEmpty()) return emptyList()
        val out = ArrayList<Int>()
        for (i in lowered.indices) if (lowered[i].contains(needle)) out.add(i)
        return out
    }

    companion object {
        val Empty = CodeText(emptyList())

        fun of(text: String, lang: String?): CodeText = CodeText(highlightText(text, lang))
    }
}

fun cycle(current: Int, delta: Int, size: Int): Int = if (size == 0) 0 else Math.floorMod(current + delta, size)

fun scrollTarget(hitLine: Int): Int = maxOf(0, hitLine - 3)

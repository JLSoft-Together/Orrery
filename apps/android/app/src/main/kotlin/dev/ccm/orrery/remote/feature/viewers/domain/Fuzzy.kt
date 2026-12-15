package dev.ccm.orrery.remote.feature.viewers.domain

private val whitespace = Regex("\\s+")

fun fuzzyScore(path: String, query: String): Int? {
    val text = path.lowercase()
    val needle = query.lowercase().replace(whitespace, "")
    if (needle.isEmpty()) return 0
    var score = 0
    var from = 0
    var previous = -2
    val nameStart = text.lastIndexOf('/') + 1
    for (ch in needle) {
        val at = text.indexOf(ch, from)
        if (at < 0) return null
        var gain = 1
        if (at == previous + 1) gain += 5
        if (at == 0 || text[at - 1] == '/' || text[at - 1] == '_' || text[at - 1] == '.') gain += 4
        if (at >= nameStart) gain += 2
        score += gain
        previous = at
        from = at + 1
    }
    if (text.substring(nameStart).contains(needle)) score += 20
    return score * 4 - text.length / 8
}

fun fuzzyFilter(files: List<String>, query: String, limit: Int = 60): List<String> {
    val scored = ArrayList<Pair<Int, String>>()
    for (file in files) {
        val score = fuzzyScore(file, query)
        if (score != null) scored.add(score to file)
    }
    scored.sortWith(compareByDescending<Pair<Int, String>> { it.first }.thenBy { it.second.length })
    return scored.take(limit).map { it.second }
}

package dev.ccm.orrery.remote.feature.terminal.domain

const val READ_MAX_LINES = 2000

private val OSC = Regex("\u001b\\][^\u0007\u001b]*(?:\u0007|\u001b\\\\)?")
private val CSI = Regex("\u001b\\[[0-?]*[ -/]*[@-~]?")
private val DCS = Regex("\u001b[PX^_][^\u001b]*(?:\u001b\\\\)?")
private val CHARSET = Regex("\u001b[()*+][0-9A-Za-z]")
private val ESC_OTHER = Regex("\u001b[ -~]?")
private val CONTROL = Regex("[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f]")
private val ERROR_WORD = Regex("error|failed|panic|exception", RegexOption.IGNORE_CASE)
private val BLOCK_START = Regex("^([-*+>#|]|\\d+[.)]|```)")
private val LEADING_SPACE = Regex("^\\s")

fun stripAnsi(raw: String): String =
    raw.replace(OSC, "").replace(DCS, "").replace(CSI, "").replace(CHARSET, "").replace(ESC_OTHER, "")

fun cleanLines(raw: String): List<String> {
    val text = stripAnsi(raw).replace("\r\n", "\n")
    val out = ArrayList<String>()
    var blank = false
    for (row in text.split('\n')) {
        val parts = row.split('\r')
        var line = parts.last()
        if (line.isEmpty()) {
            for (i in parts.size - 2 downTo 0) {
                if (parts[i].isNotEmpty()) {
                    line = parts[i]
                    break
                }
            }
        }
        line = line.replace(CONTROL, "").trimEnd()
        if (line.isEmpty()) {
            if (blank) continue
            blank = true
        } else {
            blank = false
        }
        out += line
    }
    while (out.isNotEmpty() && out.first().isEmpty()) out.removeAt(0)
    while (out.isNotEmpty() && out.last().isEmpty()) out.removeAt(out.lastIndex)
    return out
}

fun reflowLines(lines: List<String>, cols: Int): List<String> {
    if (cols < 8) return lines
    val threshold = (cols * 0.9).toInt()
    val out = ArrayList<String>()
    var i = 0
    while (i < lines.size) {
        var cur = lines[i]
        var last = cur.length
        i++
        while (i < lines.size && last >= threshold && joins(lines[i])) {
            cur = if (last >= cols) cur + lines[i] else "$cur ${lines[i]}"
            last = lines[i].length
            i++
        }
        out += cur
    }
    return out
}

private fun joins(next: String): Boolean {
    if (next.isEmpty()) return false
    if (LEADING_SPACE.containsMatchIn(next)) return false
    return !BLOCK_START.containsMatchIn(next)
}

fun isErrorLine(line: String): Boolean = ERROR_WORD.containsMatchIn(line)

data class ReadDoc(val lines: List<String>, val errors: List<Int>) {
    val isEmpty: Boolean
        get() = lines.isEmpty()

    val text: String
        get() = lines.joinToString("\n")

    companion object {
        val Empty = ReadDoc(emptyList(), emptyList())

        fun build(raw: String, cols: Int = 0, maxLines: Int = READ_MAX_LINES): ReadDoc {
            var lines = reflowLines(cleanLines(raw), cols)
            if (lines.size > maxLines) lines = lines.subList(lines.size - maxLines, lines.size)
            return ReadDoc(lines, lines.indices.filter { isErrorLine(lines[it]) })
        }

        fun fromBytes(bytes: ByteArray, cols: Int = 0, maxLines: Int = READ_MAX_LINES): ReadDoc =
            build(String(bytes, Charsets.UTF_8), cols, maxLines)
    }
}

fun findLines(lines: List<String>, query: String): List<Int> {
    val q = query.trim().lowercase()
    if (q.isEmpty()) return emptyList()
    return lines.indices.filter { lines[it].lowercase().contains(q) }
}

fun cyclePos(count: Int, current: Int, forward: Boolean = true): Int {
    if (count <= 0) return -1
    if (current < 0 || current >= count) return if (forward) 0 else count - 1
    val next = current + if (forward) 1 else -1
    return (next + count) % count
}

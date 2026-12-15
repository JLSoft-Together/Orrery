package dev.ccm.orrery.remote.feature.chat.domain

enum class MdStyle { Bold, Italic, Code, Link }

data class MdRun(val text: String, val styles: Set<MdStyle>)

sealed interface MdBlock

data class MdPara(val text: String) : MdBlock {
    val runs: List<MdRun> = parseInline(text)
}

data class MdHeading(val level: Int, val text: String) : MdBlock {
    val runs: List<MdRun> = parseInline(text)
}

data class MdList(val ordered: Boolean, val items: List<String>, val start: Int = 1) : MdBlock {
    val runs: List<List<MdRun>> = items.map(::parseInline)
}

data class MdQuote(val text: String) : MdBlock {
    val runs: List<MdRun> = parseInline(text)
}

data class MdCode(val code: String, val lang: String?) : MdBlock

data object MdRule : MdBlock

private val FENCE = Regex("""^\s{0,3}(```|~~~)\s*([\w+#.-]*)""")
private val HEADING = Regex("""^\s{0,3}(#{1,6})\s+(.*?)\s*#*\s*$""")
private val BULLET = Regex("""^\s{0,3}[-*+]\s+(.*)$""")
private val ORDERED = Regex("""^\s{0,3}(\d{1,9})[.)]\s+(.*)$""")
private val QUOTE = Regex("""^\s{0,3}>\s?(.*)$""")
private val RULE = Regex("""^\s{0,3}([-*_])(\s*\1){2,}\s*$""")
private val INDENT = Regex("""^\s{2,}""")
private val LINK = Regex("""^\[([^\]]+)\]\(([^)\s]+)\)""")

fun parseMarkdown(source: String): List<MdBlock> {
    val lines = source.replace("\r\n", "\n").split('\n')
    val out = ArrayList<MdBlock>()
    val para = ArrayList<String>()
    fun flush() {
        if (para.isEmpty()) return
        out += MdPara(para.joinToString(" "))
        para.clear()
    }
    var i = 0
    while (i < lines.size) {
        val line = lines[i]
        val fence = FENCE.find(line)
        if (fence != null) {
            flush()
            val mark = fence.groupValues[1]
            val lang = fence.groupValues[2]
            val body = ArrayList<String>()
            i++
            while (i < lines.size && !lines[i].trimStart().startsWith(mark)) {
                body += lines[i]
                i++
            }
            i++
            out += MdCode(body.joinToString("\n"), lang.ifEmpty { null })
            continue
        }
        if (line.isBlank()) {
            flush()
            i++
            continue
        }
        if (RULE.containsMatchIn(line)) {
            flush()
            out += MdRule
            i++
            continue
        }
        val heading = HEADING.find(line)
        if (heading != null) {
            flush()
            out += MdHeading(heading.groupValues[1].length, heading.groupValues[2])
            i++
            continue
        }
        if (QUOTE.containsMatchIn(line)) {
            flush()
            val body = ArrayList<String>()
            while (i < lines.size) {
                val m = QUOTE.find(lines[i]) ?: break
                body += m.groupValues[1]
                i++
            }
            out += MdQuote(body.joinToString(" "))
            continue
        }
        val bullet = BULLET.find(line)
        val ordered = ORDERED.find(line)
        if (bullet != null || ordered != null) {
            flush()
            val isOrdered = bullet == null
            val start = if (isOrdered) ordered!!.groupValues[1].toIntOrNull() ?: 1 else 1
            val items = ArrayList<String>()
            while (i < lines.size) {
                val l = lines[i]
                val m = if (isOrdered) ORDERED.find(l) else BULLET.find(l)
                if (m != null) {
                    items += m.groupValues[if (isOrdered) 2 else 1]
                    i++
                    continue
                }
                if (l.isNotBlank() && INDENT.containsMatchIn(l) && items.isNotEmpty()) {
                    items[items.lastIndex] = items.last() + " " + l.trim()
                    i++
                    continue
                }
                break
            }
            out += MdList(isOrdered, items, start)
            continue
        }
        para += line.trim()
        i++
    }
    flush()
    return out
}

fun parseInline(text: String): List<MdRun> {
    val runs = ArrayList<MdRun>()
    val buf = StringBuilder()
    var bold = false
    var italic = false
    fun current(): Set<MdStyle> = buildSet {
        if (bold) add(MdStyle.Bold)
        if (italic) add(MdStyle.Italic)
    }
    fun flush() {
        if (buf.isEmpty()) return
        runs += MdRun(buf.toString(), current())
        buf.setLength(0)
    }
    var i = 0
    while (i < text.length) {
        val c = text[i]
        if (c == '\\' && i + 1 < text.length) {
            buf.append(text[i + 1])
            i += 2
            continue
        }
        if (c == '`') {
            val end = text.indexOf('`', i + 1)
            if (end > i) {
                flush()
                runs += MdRun(text.substring(i + 1, end), current() + MdStyle.Code)
                i = end + 1
                continue
            }
        }
        if (c == '[') {
            val m = LINK.find(text.substring(i))
            if (m != null) {
                flush()
                runs += MdRun(m.groupValues[1], current() + MdStyle.Link)
                i += m.value.length
                continue
            }
        }
        if ((c == '*' || c == '_') && i + 1 < text.length && text[i + 1] == c) {
            val close = text.indexOf("$c$c", i + 2)
            if (bold || close > i + 2) {
                flush()
                bold = !bold
                i += 2
                continue
            }
        }
        if (c == '*' || (c == '_' && wordEdge(text, i))) {
            val close = text.indexOf(c, i + 1)
            if (italic || (close > i + 1 && text[i + 1] != ' ')) {
                flush()
                italic = !italic
                i++
                continue
            }
        }
        buf.append(c)
        i++
    }
    flush()
    return runs
}

private fun isWord(c: Char): Boolean = c in 'a'..'z' || c in 'A'..'Z' || c in '0'..'9'

private fun wordEdge(text: String, i: Int): Boolean {
    val before = if (i == 0) ' ' else text[i - 1]
    val after = if (i + 1 >= text.length) ' ' else text[i + 1]
    return !isWord(before) || !isWord(after)
}

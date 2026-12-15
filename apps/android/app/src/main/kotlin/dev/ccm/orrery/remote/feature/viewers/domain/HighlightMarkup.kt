package dev.ccm.orrery.remote.feature.viewers.domain

internal fun scanMarkup(text: String, sink: TokenSink) {
    val n = text.length
    var i = 0
    while (i < n) {
        if (text.startsWith("<!--", i)) {
            val close = text.indexOf("-->", i + 4)
            val end = if (close < 0) n else close + 3
            sink.add(i, end, TokenClass.Comment)
            i = end
            continue
        }
        if (text[i] == '<' && i + 1 < n && (text[i + 1].isLetter() || text[i + 1] in "/?!")) {
            i = scanTag(text, i, sink)
            continue
        }
        sink.add(i, i + 1, TokenClass.Plain)
        i++
    }
}

private fun scanTag(text: String, start: Int, sink: TokenSink): Int {
    val n = text.length
    var i = start + 1
    while (i < n && (text[i] in "/?!" )) i++
    while (i < n && (text[i].isLetterOrDigit() || text[i] in ":-_.")) i++
    sink.add(start, i, TokenClass.Meta)
    while (i < n) {
        val c = text[i]
        when {
            c == '>' -> {
                sink.add(i, i + 1, TokenClass.Meta)
                return i + 1
            }
            c == '/' || c == '?' -> {
                sink.add(i, i + 1, TokenClass.Meta)
                i++
            }
            c == '"' || c == '\'' -> {
                val close = text.indexOf(c, i + 1)
                val end = if (close < 0) n else close + 1
                sink.add(i, end, TokenClass.Str)
                i = end
            }
            c.isLetter() || c == '_' || c == ':' -> {
                var j = i + 1
                while (j < n && (text[j].isLetterOrDigit() || text[j] in ":-_.")) j++
                sink.add(i, j, TokenClass.Attr)
                i = j
            }
            else -> {
                sink.add(i, i + 1, TokenClass.Plain)
                i++
            }
        }
    }
    return n
}

internal fun scanMarkdown(text: String, sink: TokenSink) {
    val n = text.length
    var i = 0
    var fenced = false
    while (i < n) {
        val nl = text.indexOf('\n', i)
        val end = if (nl < 0) n else nl
        val line = text.substring(i, end)
        val trimmed = line.trimStart()
        when {
            trimmed.startsWith("```") || trimmed.startsWith("~~~") -> {
                fenced = !fenced
                sink.add(i, end, TokenClass.Str)
            }
            fenced -> sink.add(i, end, TokenClass.Str)
            trimmed.startsWith("#") -> sink.add(i, end, TokenClass.Type)
            trimmed.startsWith(">") -> sink.add(i, end, TokenClass.Comment)
            else -> markdownInline(text, i, end, line, sink)
        }
        if (nl >= 0) sink.add(nl, nl + 1, TokenClass.Plain)
        i = if (nl < 0) n else nl + 1
    }
}

private fun markdownInline(text: String, start: Int, end: Int, line: String, sink: TokenSink) {
    var i = start
    val indent = line.length - line.trimStart().length
    val body = line.trimStart()
    val bullet = bulletLength(body)
    if (bullet > 0) {
        sink.add(i, i + indent, TokenClass.Plain)
        sink.add(i + indent, i + indent + bullet, TokenClass.Keyword)
        i += indent + bullet
    }
    while (i < end) {
        if (text[i] == '`') {
            val close = text.indexOf('`', i + 1)
            if (close in 0 until end) {
                sink.add(i, close + 1, TokenClass.Str)
                i = close + 1
                continue
            }
        }
        sink.add(i, i + 1, TokenClass.Plain)
        i++
    }
}

private fun bulletLength(body: String): Int {
    if (body.length >= 2 && (body[0] == '-' || body[0] == '*' || body[0] == '+') && body[1] == ' ') return 1
    var d = 0
    while (d < body.length && body[d].isDigit()) d++
    if (d in 1..9 && d + 1 < body.length && (body[d] == '.' || body[d] == ')') && body[d + 1] == ' ') return d + 1
    return 0
}

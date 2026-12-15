package dev.ccm.orrery.remote.feature.viewers.domain

internal class LangSpec(
    val keywords: Set<String>,
    val types: Set<String> = emptySet(),
    val literals: Set<String> = setOf("true", "false", "null"),
    val lineComments: List<String> = listOf("//"),
    val block: Pair<String, String>? = "/*" to "*/",
    val quotes: String = "\"'",
    val charQuote: Boolean = false,
    val triple: Boolean = false,
    val backtick: Boolean = false,
    val annotation: Boolean = false,
    val preproc: Boolean = false,
    val hashAttr: Boolean = false,
    val dollarVars: Boolean = false,
    val capitalTypes: Boolean = true,
    val ignoreCase: Boolean = false,
    val attrColon: Boolean = false,
    val colonSpace: Boolean = false,
    val attrEq: Boolean = false,
    val identDash: Boolean = false,
    val symbols: Boolean = false,
    val hashColor: Boolean = false,
)

internal sealed interface Grammar {
    class Code(val spec: LangSpec) : Grammar

    data object Xml : Grammar

    data object Markdown : Grammar
}

private val iniKey = Regex("^[\\w.\\-\\s\"']+$")

internal fun scanCode(text: String, spec: LangSpec, sink: TokenSink) {
    val n = text.length
    var i = 0
    var lineStart = true
    while (i < n) {
        val c = text[i]
        if (c == '\n') {
            sink.add(i, i + 1, TokenClass.Plain)
            lineStart = true
            i++
            continue
        }
        if (c == ' ' || c == '\t' || c == '\r') {
            sink.add(i, i + 1, TokenClass.Plain)
            i++
            continue
        }
        val first = lineStart
        lineStart = false
        if (first && spec.attrEq) {
            val end = iniLine(text, i, sink)
            if (end > i) {
                i = end
                continue
            }
        }
        val comment = spec.lineComments.firstOrNull { text.startsWith(it, i) }
        if (comment != null) {
            val end = lineEnd(text, i)
            sink.add(i, end, TokenClass.Comment)
            i = end
            continue
        }
        val block = spec.block
        if (block != null && text.startsWith(block.first, i)) {
            val close = text.indexOf(block.second, i + block.first.length)
            val end = if (close < 0) n else close + block.second.length
            sink.add(i, end, TokenClass.Comment)
            i = end
            continue
        }
        if (spec.triple && (text.startsWith("\"\"\"", i) || text.startsWith("'''", i))) {
            val q3 = text.substring(i, i + 3)
            val close = text.indexOf(q3, i + 3)
            val end = if (close < 0) n else close + 3
            sink.add(i, end, TokenClass.Str)
            i = end
            continue
        }
        if (c in spec.quotes) {
            val charLike = c == '\'' && spec.charQuote
            val end = if (charLike) charEnd(text, i) else stringEnd(text, i, c, multiline = false)
            if (charLike && end == i + 1) {
                sink.add(i, end, TokenClass.Plain)
            } else {
                sink.add(i, end, if (spec.attrColon && colonAfter(text, end, spec)) TokenClass.Attr else TokenClass.Str)
            }
            i = end
            continue
        }
        if (c == '`' && spec.backtick) {
            val end = stringEnd(text, i, '`', multiline = true)
            sink.add(i, end, TokenClass.Str)
            i = end
            continue
        }
        if (c == '@' && spec.annotation) {
            var j = i + 1
            while (j < n && (text[j].isLetterOrDigit() || text[j] == '_' || text[j] == '.')) j++
            sink.add(i, j, TokenClass.Meta)
            i = j
            continue
        }
        if (c == '#' && spec.hashAttr && i + 1 < n && (text[i + 1] == '[' || text[i + 1] == '!')) {
            val close = text.indexOf(']', i)
            val end = if (close < 0 || close > lineEnd(text, i)) lineEnd(text, i) else close + 1
            sink.add(i, end, TokenClass.Meta)
            i = end
            continue
        }
        if (c == '#' && spec.preproc && first) {
            val end = lineEnd(text, i)
            sink.add(i, end, TokenClass.Meta)
            i = end
            continue
        }
        if (c == '#' && spec.hashColor) {
            var j = i + 1
            while (j < n && (text[j].isDigit() || text[j].lowercaseChar() in 'a'..'f')) j++
            if (j - i in 4..9) {
                sink.add(i, j, TokenClass.Number)
                i = j
                continue
            }
        }
        if (c == '$' && spec.dollarVars) {
            var j = i + 1
            if (j < n && text[j] == '{') {
                val close = text.indexOf('}', j)
                j = if (close < 0 || close > lineEnd(text, i)) j else close + 1
            } else if (j < n && (text[j].isLetter() || text[j] == '_')) {
                while (j < n && (text[j].isLetterOrDigit() || text[j] == '_')) j++
            } else if (j < n && text[j] in "0123456789?#@!$*") {
                j++
            }
            sink.add(i, j, TokenClass.Attr)
            i = j
            continue
        }
        if (spec.symbols && c == ':' && i + 1 < n && (text[i + 1].isLetter() || text[i + 1] == '_') && (i == 0 || !(text[i - 1].isLetterOrDigit() || text[i - 1] == ':'))) {
            var j = i + 1
            while (j < n && (text[j].isLetterOrDigit() || text[j] == '_' || text[j] == '?' || text[j] == '!')) j++
            sink.add(i, j, TokenClass.Str)
            i = j
            continue
        }
        if (c.isDigit() || (c == '.' && i + 1 < n && text[i + 1].isDigit() && (i == 0 || !text[i - 1].isLetterOrDigit()))) {
            var j = i + 1
            while (j < n && (text[j].isLetterOrDigit() || text[j] == '_' || (text[j] == '.' && j + 1 < n && text[j + 1].isDigit()))) j++
            sink.add(i, j, TokenClass.Number)
            i = j
            continue
        }
        if (c.isLetter() || c == '_' || (c == '$' && !spec.dollarVars)) {
            var j = i + 1
            while (j < n && (text[j].isLetterOrDigit() || text[j] == '_' || text[j] == '$' || (spec.identDash && text[j] == '-' && j + 1 < n && text[j + 1].isLetterOrDigit()))) j++
            sink.add(i, j, classify(text.substring(i, j), spec, if (spec.attrColon) colonAfter(text, j, spec) else false))
            i = j
            continue
        }
        sink.add(i, i + 1, TokenClass.Plain)
        i++
    }
}

private fun classify(word: String, spec: LangSpec, key: Boolean): TokenClass {
    if (key) return TokenClass.Attr
    val w = if (spec.ignoreCase) word.lowercase() else word
    return when {
        w in spec.keywords -> TokenClass.Keyword
        w in spec.literals -> TokenClass.Number
        w in spec.types -> TokenClass.Type
        spec.capitalTypes && word[0].isUpperCase() && word.any { it.isLowerCase() } -> TokenClass.Type
        else -> TokenClass.Plain
    }
}

private fun lineEnd(text: String, from: Int): Int {
    val nl = text.indexOf('\n', from)
    return if (nl < 0) text.length else nl
}

private fun stringEnd(text: String, start: Int, quote: Char, multiline: Boolean): Int {
    val n = text.length
    var j = start + 1
    while (j < n) {
        val ch = text[j]
        when {
            ch == '\\' -> j += 2
            ch == quote -> return j + 1
            ch == '\n' && !multiline -> return j
            else -> j++
        }
    }
    return n
}

private fun charEnd(text: String, i: Int): Int {
    val n = text.length
    if (i + 2 >= n) return i + 1
    if (text[i + 1] == '\\') {
        val limit = minOf(n, i + 10)
        for (j in i + 3 until limit) {
            if (text[j] == '\'') return j + 1
            if (text[j] == '\n') break
        }
        return i + 1
    }
    return if (text[i + 2] == '\'') i + 3 else i + 1
}

private fun colonAfter(text: String, from: Int, spec: LangSpec): Boolean {
    var k = from
    while (k < text.length && (text[k] == ' ' || text[k] == '\t')) k++
    if (k >= text.length || text[k] != ':') return false
    if (k + 1 >= text.length) return true
    val next = text[k + 1]
    if (next == ':') return false
    return !spec.colonSpace || next == ' ' || next == '\n' || next == '\r' || next == '\t'
}

private fun iniLine(text: String, start: Int, sink: TokenSink): Int {
    val end = lineEnd(text, start)
    if (text[start] == '[') {
        val close = text.indexOf(']', start)
        val stop = if (close < 0 || close >= end) end else close + 1
        sink.add(start, stop, TokenClass.Type)
        return stop
    }
    val eq = text.indexOf('=', start)
    if (eq < 0 || eq >= end) return start
    if (!iniKey.matches(text.substring(start, eq))) return start
    var keyEnd = eq
    while (keyEnd > start && (text[keyEnd - 1] == ' ' || text[keyEnd - 1] == '\t')) keyEnd--
    sink.add(start, keyEnd, TokenClass.Attr)
    return keyEnd
}

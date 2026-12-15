package dev.ccm.orrery.remote.feature.viewers.domain

enum class TokenClass { Plain, Comment, Keyword, Str, Number, Type, Attr, Meta }

data class Token(val text: String, val cls: TokenClass)

typealias TokenLine = List<Token>

const val HIGHLIGHT_MAX_CHARS = 160_000

fun plainLines(code: String): List<TokenLine> =
    code.split('\n').map { line -> if (line.isEmpty()) emptyList() else listOf(Token(line, TokenClass.Plain)) }

fun lineText(line: TokenLine): String = when (line.size) {
    0 -> ""
    1 -> line[0].text
    else -> buildString { for (token in line) append(token.text) }
}

fun highlightText(code: String, lang: String?): List<TokenLine> {
    if (code.length > HIGHLIGHT_MAX_CHARS) return plainLines(code)
    val grammar = grammarOf(lang) ?: return plainLines(code)
    val sink = TokenSink(code)
    try {
        when (grammar) {
            is Grammar.Code -> scanCode(code, grammar.spec, sink)
            Grammar.Xml -> scanMarkup(code, sink)
            Grammar.Markdown -> scanMarkdown(code, sink)
        }
    } catch (error: RuntimeException) {
        return plainLines(code)
    }
    return sink.finish()
}

internal class TokenSink(private val text: String) {
    private val lines = ArrayList<ArrayList<Token>>().apply { add(ArrayList()) }
    private var cls = TokenClass.Plain
    private var start = 0
    private var end = 0
    private var open = false

    fun add(from: Int, to: Int, kind: TokenClass) {
        if (to <= from) return
        if (open && kind == cls && from == end) {
            end = to
            return
        }
        flush()
        open = true
        cls = kind
        start = from
        end = to
    }

    private fun flush() {
        if (!open) return
        open = false
        var at = start
        while (at <= end) {
            val nl = text.indexOf('\n', at)
            val stop = if (nl < 0 || nl >= end) end else nl
            val piece = text.substring(at, stop)
            if (piece.isNotEmpty()) lines.last().add(Token(piece, cls))
            if (stop >= end) break
            trimCarriage(lines.last())
            lines.add(ArrayList())
            at = stop + 1
        }
    }

    private fun trimCarriage(line: ArrayList<Token>) {
        val last = line.lastOrNull() ?: return
        if (!last.text.endsWith('\r')) return
        val cut = last.text.dropLast(1)
        if (cut.isEmpty()) line.removeAt(line.lastIndex) else line[line.lastIndex] = Token(cut, last.cls)
    }

    fun finish(): List<TokenLine> {
        flush()
        return lines
    }
}

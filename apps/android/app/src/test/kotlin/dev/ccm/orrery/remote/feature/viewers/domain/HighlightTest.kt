package dev.ccm.orrery.remote.feature.viewers.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class HighlightTest {
    private fun tokens(code: String, lang: String): List<TokenLine> = highlightText(code, lang)

    private fun TokenLine.of(cls: TokenClass): List<String> = filter { it.cls == cls }.map { it.text }

    @Test
    fun kotlinKeywordsStringsNumbersAndComments() {
        val line = tokens("val x = \"hi\" + 42 // note", "kt").single()
        assertEquals(listOf("val"), line.of(TokenClass.Keyword))
        assertEquals(listOf("\"hi\""), line.of(TokenClass.Str))
        assertEquals(listOf("42"), line.of(TokenClass.Number))
        assertEquals(listOf("// note"), line.of(TokenClass.Comment))
    }

    @Test
    fun linesKeepTextExactly() {
        val code = "fun main() {\n    println(\"a\")\n}\n"
        val lines = tokens(code, "kotlin")
        assertEquals(4, lines.size)
        assertEquals(code.split('\n'), lines.map { lineText(it) })
    }

    @Test
    fun blockCommentSpansLines() {
        val lines = tokens("a /* x\ny */ b", "java")
        assertEquals(listOf("/* x"), lines[0].of(TokenClass.Comment))
        assertEquals(listOf("y */"), lines[1].of(TokenClass.Comment))
        assertEquals("y */ b", lineText(lines[1]))
    }

    @Test
    fun kotlinTripleQuoteSpansLines() {
        val lines = tokens("val s = \"\"\"a\nb\"\"\"", "kt")
        assertEquals(listOf("\"\"\"a"), lines[0].of(TokenClass.Str))
        assertEquals(listOf("b\"\"\""), lines[1].of(TokenClass.Str))
    }

    @Test
    fun rustLifetimeIsNotAString() {
        val line = tokens("fn f<'a>(x: &'a str) -> char { 'x' }", "rs").single()
        assertEquals(listOf("'x'"), line.of(TokenClass.Str))
        assertTrue("fn" in line.of(TokenClass.Keyword))
    }

    @Test
    fun capitalisedIdentifiersAreTypes() {
        val line = tokens("class Foo : Bar()", "kt").single()
        assertEquals(listOf("Foo", "Bar"), line.of(TokenClass.Type))
    }

    @Test
    fun annotationsAreMeta() {
        assertEquals(listOf("@Composable"), tokens("@Composable fun a() {}", "kt").single().of(TokenClass.Meta))
    }

    @Test
    fun pythonHashCommentAndDecorator() {
        val lines = tokens("@app.route\ndef f(): # hi\n  return None", "py")
        assertEquals(listOf("@app.route"), lines[0].of(TokenClass.Meta))
        assertEquals(listOf("def"), lines[1].of(TokenClass.Keyword))
        assertEquals(listOf("# hi"), lines[1].of(TokenClass.Comment))
        assertEquals(listOf("None"), lines[2].of(TokenClass.Number))
    }

    @Test
    fun jsonKeysAreAttrAndValuesAreStrings() {
        val line = tokens("{\"name\": \"orrery\", \"n\": 3, \"ok\": true}", "json").single()
        assertEquals(listOf("\"name\"", "\"n\"", "\"ok\""), line.of(TokenClass.Attr))
        assertEquals(listOf("\"orrery\""), line.of(TokenClass.Str))
        assertEquals(listOf("3", "true"), line.of(TokenClass.Number))
    }

    @Test
    fun yamlKeysCommentsAndUrls() {
        val lines = tokens("name: orrery # c\nurl: http://x.y\n- item: 1", "yml")
        assertEquals(listOf("name"), lines[0].of(TokenClass.Attr))
        assertEquals(listOf("# c"), lines[0].of(TokenClass.Comment))
        assertEquals(listOf("url"), lines[1].of(TokenClass.Attr))
        assertEquals(listOf("item"), lines[2].of(TokenClass.Attr))
    }

    @Test
    fun tomlSectionsAndKeys() {
        val lines = tokens("[package]\nname = \"x\"\n# c", "toml")
        assertEquals(listOf("[package]"), lines[0].of(TokenClass.Type))
        assertEquals(listOf("name"), lines[1].of(TokenClass.Attr))
        assertEquals(listOf("\"x\""), lines[1].of(TokenClass.Str))
        assertEquals(listOf("# c"), lines[2].of(TokenClass.Comment))
    }

    @Test
    fun xmlTagsAttributesAndComments() {
        val lines = tokens("<!-- c -->\n<a href=\"x\">t</a>", "xml")
        assertEquals(listOf("<!-- c -->"), lines[0].of(TokenClass.Comment))
        assertEquals(listOf("<a", ">", "</a>"), lines[1].of(TokenClass.Meta))
        assertEquals(listOf("href"), lines[1].of(TokenClass.Attr))
        assertEquals(listOf("\"x\""), lines[1].of(TokenClass.Str))
    }

    @Test
    fun markdownHeadingsFencesAndBullets() {
        val lines = tokens("# Title\n- item `code`\n```kt\nval x\n```\n> quote", "md")
        assertEquals(listOf("# Title"), lines[0].of(TokenClass.Type))
        assertEquals(listOf("-"), lines[1].of(TokenClass.Keyword))
        assertEquals(listOf("`code`"), lines[1].of(TokenClass.Str))
        assertEquals(listOf("val x"), lines[3].of(TokenClass.Str))
        assertEquals(listOf("> quote"), lines[5].of(TokenClass.Comment))
    }

    @Test
    fun bashVariablesAndComments() {
        val line = tokens("echo \$HOME \${PATH} # c", "sh").single()
        assertEquals(listOf("\$HOME", "\${PATH}"), line.of(TokenClass.Attr))
        assertEquals(listOf("# c"), line.of(TokenClass.Comment))
    }

    @Test
    fun sqlIsCaseInsensitive() {
        assertEquals(listOf("SELECT", "from"), tokens("SELECT a from t -- x", "sql").single().of(TokenClass.Keyword))
    }

    @Test
    fun cPreprocessorLine() {
        assertEquals(listOf("#include <stdio.h>"), tokens("#include <stdio.h>\nint main() {}", "c")[0].of(TokenClass.Meta))
    }

    @Test
    fun unknownLanguageAndNullStayPlain() {
        assertEquals(listOf(Token("a b", TokenClass.Plain)), tokens("a b", "klingon").single())
        assertEquals(listOf(Token("a b", TokenClass.Plain)), highlightText("a b", null).single())
        assertNull(languageOf("klingon"))
        assertEquals("kotlin", languageOf("kt"))
    }

    @Test
    fun hugeFilesSkipHighlighting() {
        val code = "val x = 1\n".repeat(HIGHLIGHT_MAX_CHARS / 10 + 10)
        val lines = highlightText(code, "kotlin")
        assertTrue(lines.take(3).all { it.size == 1 && it[0].cls == TokenClass.Plain })
        assertEquals(code.count { it == '\n' } + 1, lines.size)
    }

    @Test
    fun crlfIsStrippedFromLines() {
        val lines = tokens("val a = 1 // c\r\nval b = 2\r\n", "kt")
        assertEquals("val a = 1 // c", lineText(lines[0]))
        assertEquals("val b = 2", lineText(lines[1]))
        assertTrue(lines.flatten().none { it.text.contains('\r') })
    }

    @Test
    fun emptyAndSingleLineInputs() {
        assertEquals(1, highlightText("", "kt").size)
        assertEquals(emptyList<Token>(), highlightText("", "kt").single())
        assertEquals(1, highlightText("x", "kt").size)
    }

    @Test
    fun blankLinesStayEmpty() {
        val lines = tokens("a\n\nb", "kt")
        assertEquals(3, lines.size)
        assertTrue(lines[1].isEmpty())
    }

    @Test
    fun unterminatedStringStopsAtLineEnd() {
        val lines = tokens("val s = \"abc\nval t = 1", "kt")
        assertEquals(listOf("\"abc"), lines[0].of(TokenClass.Str))
        assertEquals(listOf("val"), lines[1].of(TokenClass.Keyword))
    }

    @Test
    fun cssPropertiesColorsAndAtRules() {
        val lines = tokens("@media (x) {\n a { color: #fff; margin: 10px; }\n}", "css")
        assertEquals(listOf("@media"), lines[0].of(TokenClass.Meta))
        assertEquals(listOf("color", "margin"), lines[1].of(TokenClass.Attr))
        assertEquals(listOf("#fff", "10px"), lines[1].of(TokenClass.Number))
    }

    @Test
    fun largeFileHighlightsWithinBudget() {
        val code = buildString { repeat(5000) { append("val v$it = f($it) // c$it\n") } }
        assertTrue(code.length < HIGHLIGHT_MAX_CHARS)
        repeat(3) { highlightText(code, "kt") }
        val cold = System.nanoTime()
        val first = highlightText(buildString { repeat(200) { append("val w$it = g($it) // d$it\n") } }, "kt")
        val coldMs = (System.nanoTime() - cold) / 1e6
        val start = System.nanoTime()
        val lines = highlightText(code, "kt")
        val ms = (System.nanoTime() - start) / 1e6
        println("PERF highlight 5000 lines (${code.length} chars): ${"%.1f".format(ms)} ms warm, 200 lines ${"%.1f".format(coldMs)} ms")
        assertEquals(201, first.size)
        assertTrue(lines[0].any { it.cls == TokenClass.Keyword })
        assertEquals(5001, lines.size)
        assertTrue("took $ms ms", ms < 2000)
    }
}

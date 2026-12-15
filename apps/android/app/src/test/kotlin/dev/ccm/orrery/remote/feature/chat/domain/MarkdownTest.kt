package dev.ccm.orrery.remote.feature.chat.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MarkdownTest {
    @Test
    fun blocksAndInlineRuns() {
        val blocks = parseMarkdown("# Title\n\nLine one\nline two\n\n- a\n- b\n\n```ts\nconst x = 1;\n```\n1. one\n2. two")
        assertEquals(
            listOf(MdHeading::class, MdPara::class, MdList::class, MdCode::class, MdList::class),
            blocks.map { it::class },
        )
        assertEquals("Line one line two", (blocks[1] as MdPara).text)
        assertEquals("ts", (blocks[3] as MdCode).lang)
        assertTrue((blocks[4] as MdList).ordered)
        val runs = parseInline("use `rg` and **bold** [link](http://x)")
        assertEquals(listOf("use ", "rg", " and ", "bold", " ", "link"), runs.map { it.text })
        assertTrue(MdStyle.Code in runs[1].styles)
        assertTrue(MdStyle.Bold in runs[3].styles)
        assertTrue(MdStyle.Link in runs[5].styles)
    }

    @Test
    fun codeBlockKeepsBodyAndUnclosedFenceRunsToEnd() {
        val blocks = parseMarkdown("```\nline1\n  line2\n```\ntail")
        assertEquals("line1\n  line2", (blocks[0] as MdCode).code)
        assertNull((blocks[0] as MdCode).lang)
        assertEquals("tail", (blocks[1] as MdPara).text)
        val open = parseMarkdown("~~~py\nprint(1)\nprint(2)")
        assertEquals("print(1)\nprint(2)", (open.single() as MdCode).code)
        assertEquals("py", (open.single() as MdCode).lang)
    }

    @Test
    fun headingLevelsQuoteRuleAndListContinuation() {
        val blocks = parseMarkdown("### Deep ###\n> quoted\n> more\n---\n3) third\n   continued\n4) fourth")
        assertEquals(3, (blocks[0] as MdHeading).level)
        assertEquals("Deep", (blocks[0] as MdHeading).text)
        assertEquals("quoted more", (blocks[1] as MdQuote).text)
        assertEquals(MdRule, blocks[2])
        val list = blocks[3] as MdList
        assertTrue(list.ordered)
        assertEquals(3, list.start)
        assertEquals(listOf("third continued", "fourth"), list.items)
    }

    @Test
    fun windowsLineEndingsAreNormalised() {
        val blocks = parseMarkdown("a\r\nb\r\n\r\nc")
        assertEquals(listOf("a b", "c"), blocks.map { (it as MdPara).text })
    }

    @Test
    fun inlineNestedEmphasisEscapesAndLoneMarkers() {
        val runs = parseInline("**bold *both* bold** and snake_case_name and 2 * 3 and \\*lit\\*")
        assertEquals("bold ", runs[0].text)
        assertEquals(setOf(MdStyle.Bold), runs[0].styles)
        assertEquals(setOf(MdStyle.Bold, MdStyle.Italic), runs[1].styles)
        assertTrue(runs.any { it.text.contains("snake_case_name") })
        assertTrue(runs.any { it.text.contains("2 * 3") })
        assertTrue(runs.last().text.endsWith("*lit*"))
    }

    @Test
    fun unmatchedBacktickStaysLiteral() {
        val runs = parseInline("a ` b")
        assertEquals("a ` b", runs.joinToString("") { it.text })
    }

    @Test
    fun parsesLargeInputQuickly() {
        val source = buildString { repeat(2000) { append("## h$it\n\ntext **b** `c` [l](u)\n\n- x\n- y\n\n") } }
        val start = System.nanoTime()
        val blocks = parseMarkdown(source)
        val ms = (System.nanoTime() - start) / 1_000_000
        assertEquals(2000 * 3, blocks.size)
        assertTrue("parse took $ms ms", ms < 5_000)
    }
}

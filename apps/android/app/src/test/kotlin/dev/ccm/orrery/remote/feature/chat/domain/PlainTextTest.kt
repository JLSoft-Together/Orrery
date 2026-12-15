package dev.ccm.orrery.remote.feature.chat.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PlainTextTest {
    @Test
    fun stripsMarkdownToOneLine() {
        assertEquals("Fixed the redirect uri.", plainLine("**Fixed** the `redirect` uri."))
        assertEquals("Title body", plainLine("# Title\n\n- body"))
        assertEquals("see docs", plainLine("see [docs](http://x)"))
        assertEquals("alt", plainLine("![alt](http://img)"))
        assertEquals("http://x.io", plainLine("<http://x.io>"))
        assertEquals("a b", plainLine("```ts\n```\na b"))
        assertEquals("quote", plainLine("> quote"))
        assertEquals("one two", plainLine("1. one\n2. two"))
        assertEquals("snake_case stays", plainLine("snake_case stays"))
        assertEquals("italic text", plainLine("_italic_ *text*"))
        assertEquals("gone kept", plainLine("~~gone~~ kept"))
    }

    @Test
    fun sameNameIgnoresCaseAndSpaces() {
        assertTrue(sameName(" API ", "api"))
        assertFalse(sameName("api", "app"))
    }
}

package dev.ccm.orrery.remote.feature.viewers.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class FuzzyTest {
    @Test
    fun nameMatchesRankFirst() {
        val hits = fuzzyFilter(listOf("lib/ui/workspace/tab_page.dart", "lib/remote/protocol.dart", "test/tab_test.dart"), "tabpage")
        assertEquals("lib/ui/workspace/tab_page.dart", hits.first())
    }

    @Test
    fun noMatchGivesEmpty() {
        assertTrue(fuzzyFilter(listOf("a.dart"), "zzz").isEmpty())
        assertNull(fuzzyScore("a.dart", "zzz"))
    }

    @Test
    fun emptyQueryScoresZeroAndIgnoresSpaces() {
        assertEquals(0, fuzzyScore("a.dart", ""))
        assertEquals(fuzzyScore("lib/main.dart", "main"), fuzzyScore("lib/main.dart", "m a i n"))
    }

    @Test
    fun shorterPathWinsTies() {
        val hits = fuzzyFilter(listOf("deep/dir/path/a.kt", "a.kt"), "a.kt")
        assertEquals("a.kt", hits.first())
    }

    @Test
    fun limitCapsResults() {
        val files = (0 until 200).map { "src/file$it.kt" }
        assertEquals(60, fuzzyFilter(files, "file").size)
        assertEquals(5, fuzzyFilter(files, "file", limit = 5).size)
    }

    @Test
    fun matchesCaseInsensitively() {
        assertEquals(listOf("src/Main.kt"), fuzzyFilter(listOf("src/Main.kt", "src/util.kt"), "MAIN"))
    }
}

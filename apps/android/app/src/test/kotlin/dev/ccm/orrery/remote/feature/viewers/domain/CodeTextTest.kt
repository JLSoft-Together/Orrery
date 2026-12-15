package dev.ccm.orrery.remote.feature.viewers.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class CodeTextTest {
    private val code = CodeText.of("fun A() {}\nval b = 1\nFUN again\n\nlast", "kt")

    @Test
    fun hitsAreCaseInsensitiveLineIndices() {
        assertEquals(listOf(0, 2), code.hits("fun"))
        assertEquals(listOf(4), code.hits("LAST"))
        assertTrue(code.hits("").isEmpty())
        assertTrue(code.hits("zzz").isEmpty())
    }

    @Test
    fun longestIsMeasuredInChars() {
        assertEquals("fun A() {}".length, code.longest)
        assertEquals(5, code.size)
        assertEquals(0, CodeText.Empty.longest)
    }

    @Test
    fun cycleWrapsBothWays() {
        assertEquals(0, cycle(2, 1, 3))
        assertEquals(2, cycle(0, -1, 3))
        assertEquals(0, cycle(0, 1, 0))
    }

    @Test
    fun scrollTargetKeepsContextAboveHit() {
        assertEquals(0, scrollTarget(1))
        assertEquals(7, scrollTarget(10))
    }
}

package dev.ccm.orrery.remote.feature.pairing.domain

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PairPasteTest {
    @Test
    fun pairLinkFromTheDesktopGivesTheQrText() {
        assertEquals("eyJhIjoxfQ==", PairPaste.parse("orrery-remote://pair?q=eyJhIjoxfQ%3D%3D"))
        assertEquals("eyJhIjoxfQ==", PairPaste.parse("  ORRERY-REMOTE://pair?q=eyJhIjoxfQ%3D%3D\n"))
    }

    @Test
    fun linkInsideOtherTextIsFound() {
        assertEquals("abc", PairPaste.parse("Pair link: orrery-remote://pair?q=abc (expires in 5 min)"))
        assertEquals("abc", PairPaste.parse("\"orrery-remote://pair?q=abc\""))
        assertEquals("abc", PairPaste.parse("<orrery-remote://pair?q=abc>"))
    }

    @Test
    fun rawQrTextIsAccepted() {
        assertEquals("eyJ2IjoyfQ", PairPaste.parse(" eyJ2IjoyfQ "))
    }

    @Test
    fun otherTextIsRejected() {
        assertNull(PairPaste.parse(""))
        assertNull(PairPaste.parse("   "))
        assertNull(PairPaste.parse("orrery-remote://pair"))
        assertNull(PairPaste.parse("orrery-remote://pair?q="))
        assertNull(PairPaste.parse("orrery-remote://m/machine/p/pane"))
        assertNull(PairPaste.parse("https://example.com/pair?q=abc"))
        assertNull(PairPaste.parse("hello world"))
        assertNull(PairPaste.parse("a".repeat(641)))
        assertEquals(640, PairPaste.parse("a".repeat(640))?.length)
    }

    @Test
    fun notifyIsAskedOnceOnlyWhenNeeded() {
        assertTrue(shouldAskNotify(sdk = 33, granted = false, askedBefore = false))
        assertFalse(shouldAskNotify(sdk = 33, granted = true, askedBefore = false))
        assertFalse(shouldAskNotify(sdk = 34, granted = false, askedBefore = true))
        assertFalse(shouldAskNotify(sdk = 32, granted = false, askedBefore = false))
    }
}

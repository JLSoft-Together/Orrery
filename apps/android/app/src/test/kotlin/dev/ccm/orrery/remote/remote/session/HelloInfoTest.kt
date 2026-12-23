package dev.ccm.orrery.remote.remote.session

import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class HelloInfoTest {
    @Test
    fun helloTextDropsControlCharactersAndRefusesOverLongValues() {
        assertEquals("4.0.10", cleanHelloText(" 4.0.10\n", MAX_HELLO_VERSION))
        assertEquals("ab", cleanHelloText("a\u0000b", 10))
        assertNull(cleanHelloText("   ", 10))
        assertNull(cleanHelloText(null, 10))
        assertNull(cleanHelloText("x".repeat(17), MAX_HELLO_VERSION))
        assertEquals("x".repeat(16), cleanHelloText("x".repeat(16), MAX_HELLO_VERSION))
    }

    @Test
    fun osLabelIsAndroidPlusTheRelease() {
        assertEquals("Android 14", androidOsLabel("14"))
        assertNull(androidOsLabel(""))
        assertNull(androidOsLabel(null))
    }

    @Test
    fun toJsonKeepsOnlyKnownFields() {
        assertTrue(HelloInfo.EMPTY.toJson().isEmpty())
        assertEquals(setOf("model"), HelloInfo(model = "Pixel 8").toJson().keys)
    }

    @Test
    fun installIdIsSentOnlyWhenItHasTheDesktopShape() {
        val id = newInstallId()
        assertTrue(installIdOk(id))
        assertEquals(id, HelloInfo(installId = id).toJson()["installId"]?.let { (it as kotlinx.serialization.json.JsonPrimitive).content })
        assertTrue(HelloInfo(installId = "bad id!").toJson().isEmpty())
        assertTrue(HelloInfo(installId = "short").toJson().isEmpty())
        assertTrue(newInstallId() != id)
    }

    @Test
    fun loaderFallsBackToEmptyAfterTimeoutAndCaches() = runTest {
        var reads = 0
        val slow = CachedHelloInfo({
            reads++
            awaitCancellation()
        })
        assertEquals(HelloInfo.EMPTY, slow.load())
        assertEquals(HelloInfo.EMPTY, slow.load())
        assertEquals(1, reads)
        val fast = CachedHelloInfo({ HelloInfo(os = "Android 15") })
        assertEquals("Android 15", fast.load().os)
    }
}

package dev.ccm.orrery.remote.feature.media

import dev.ccm.orrery.remote.feature.media.domain.DeskFailure
import dev.ccm.orrery.remote.feature.media.domain.MediaError
import dev.ccm.orrery.remote.feature.media.domain.MediaFailure
import dev.ccm.orrery.remote.feature.media.domain.MediaFlow
import dev.ccm.orrery.remote.feature.media.domain.MediaPrefs
import dev.ccm.orrery.remote.feature.media.domain.Shrink
import dev.ccm.orrery.remote.feature.media.domain.insertPath
import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.async
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class MediaFlowTest {
    private val shrink = Shrink { _, _, _, _ -> ByteArray(10) }

    private suspend fun error(flow: MediaFlow, pick: suspend () -> ByteArray?): MediaError {
        try {
            flow.sendImage("D:\\proj", pick)
        } catch (failure: MediaFailure) {
            return failure.error
        }
        fail("expected MediaFailure")
        throw IllegalStateException()
    }

    @Test
    fun aCancelledPickerSendsNothing() = runTest {
        val desk = FakeDesk()
        val flow = MediaFlow(desk, memPrefs(), shrink)
        assertNull(flow.sendImage("D:\\proj") { null })
        assertTrue(desk.calls.isEmpty())
        assertFalse(flow.sending)
    }

    @Test
    fun aPickedPhotoIsPreparedAndUploadedAndASecondTapMeanwhileIsBusy() = runTest {
        val desk = FakeDesk()
        val flow = MediaFlow(desk, memPrefs(), shrink)
        val gate = CompletableDeferred<Unit>()
        val first = async(StandardTestDispatcher(testScheduler)) {
            flow.sendImage("D:\\proj") {
                gate.await()
                jpegBytes(800, 600, 500)
            }
        }
        runCurrent()
        assertTrue(flow.sending)
        assertEquals(MediaError.Busy, error(flow) { null })
        gate.complete(Unit)
        runCurrent()
        assertTrue(first.await()!!.path.endsWith("20260101-000000.jpg"))
        assertEquals(1, desk.of("fs.put").size)
        assertFalse(flow.sending)
    }

    @Test
    fun anUnsupportedFileNeverReachesTheDesktop() = runTest {
        val desk = FakeDesk()
        val flow = MediaFlow(desk, memPrefs(), shrink)
        assertEquals(MediaError.Unsupported, error(flow) { ByteArray(50) { 3 } })
        assertTrue(desk.calls.isEmpty())
        assertFalse(flow.sending)
    }

    @Test
    fun desktopFailuresMapToUserErrorsAndFreeTheFlow() = runTest {
        val desk = FakeDesk().apply {
            failOn = 0
            failAt = DeskFailure("expired")
        }
        val flow = MediaFlow(desk, memPrefs(), shrink)
        assertEquals(MediaError.Interrupted, error(flow) { jpegBytes(10, 10) })
        assertFalse(flow.sending)
        desk.failAt = DeskFailure("denied", "role")
        assertEquals(MediaError.Role, error(flow) { jpegBytes(10, 10) })
        desk.failAt = DeskFailure("timeout")
        assertEquals(MediaError.Offline, error(flow) { jpegBytes(10, 10) })
    }

    @Test
    fun aPickerThatThrowsIsFailed() = runTest {
        val flow = MediaFlow(FakeDesk(), memPrefs(), shrink)
        assertEquals(MediaError.Failed, error(flow) { throw IllegalStateException("x") })
    }

    @Test
    fun theGitignoreOfferIsShownOncePerRoot() = runTest {
        val flow = MediaFlow(FakeDesk(), memPrefs(), shrink)
        assertTrue(flow.shouldOfferIgnore("D:\\proj"))
        flow.declineIgnore("D:\\proj\\")
        assertFalse(flow.shouldOfferIgnore("d:/proj"))
        assertTrue(flow.shouldOfferIgnore("D:\\other"))
    }

    @Test
    fun theAskedListKeepsTheLast64Roots() = runTest {
        val kv = MemorySecureKv()
        val prefs = MediaPrefs(kv)
        for (i in 1..70) prefs.markIgnoreAsked("/p/$i")
        assertFalse(prefs.ignoreAsked("/p/1"))
        assertTrue(prefs.ignoreAsked("/p/70"))
        assertEquals(64, kv.data["media.inboxIgnoreAsked"]!!.split("\n").size)
    }

    @Test
    fun onlineSpeechConsentIsRemembered() = runTest {
        val prefs = memPrefs()
        assertFalse(prefs.onlineSpeechAllowed())
        prefs.allowOnlineSpeech()
        assertTrue(prefs.onlineSpeechAllowed())
    }

    @Test
    fun thePathIsAddedToTheMessageQuotedWhenItHasSpaces() {
        assertEquals("/a/b.jpg ", insertPath("", "/a/b.jpg"))
        assertEquals("look /a/b.jpg ", insertPath("look", "/a/b.jpg"))
        assertEquals("look \"C:\\my dir\\b.jpg\" ", insertPath("look ", "C:\\my dir\\b.jpg"))
    }
}

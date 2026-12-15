package dev.ccm.orrery.remote.feature.media

import dev.ccm.orrery.remote.feature.media.domain.ImageKind
import dev.ccm.orrery.remote.feature.media.domain.ImageSize
import dev.ccm.orrery.remote.feature.media.domain.MAX_IMAGE_BYTES
import dev.ccm.orrery.remote.feature.media.domain.PrepError
import dev.ccm.orrery.remote.feature.media.domain.PrepFailure
import dev.ccm.orrery.remote.feature.media.domain.Shrink
import dev.ccm.orrery.remote.feature.media.domain.fitWithin
import dev.ccm.orrery.remote.feature.media.domain.imageKind
import dev.ccm.orrery.remote.feature.media.domain.imageSize
import dev.ccm.orrery.remote.feature.media.domain.prepareImage
import dev.ccm.orrery.remote.feature.media.domain.sampleSizeFor
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class ImagePrepTest {
    private val never = Shrink { _, _, _, _ -> error("not asked") }

    private suspend fun failure(raw: ByteArray, shrink: Shrink): PrepError {
        try {
            prepareImage(raw, shrink)
        } catch (error: PrepFailure) {
            return error.error
        }
        fail("expected PrepFailure")
        error("unreachable")
    }

    @Test
    fun readsTheKindAndSizeOfPngAndJpegHeaders() {
        assertEquals(ImageKind.Png, imageKind(pngBytes(10, 20)))
        assertEquals(ImageKind.Jpeg, imageKind(jpegBytes(10, 20)))
        assertNull(imageKind(byteArrayOf(1, 2, 3, 4)))
        assertEquals(ImageSize(3000, 40), imageSize(pngBytes(3000, 40)))
        assertEquals(ImageSize(4032, 3024), imageSize(jpegBytes(4032, 3024)))
    }

    @Test
    fun aSmallImageIsPassedThroughUntouched() = runTest {
        val raw = jpegBytes(1000, 800, 100)
        val out = prepareImage(raw, never)
        assertSame(raw, out.bytes)
        assertEquals(ImageKind.Jpeg, out.kind)
    }

    @Test
    fun anImageWithASideOver2048GoesThroughTheShrinker() = runTest {
        var asked = false
        val out = prepareImage(jpegBytes(4032, 3024)) { _, w, h, _ ->
            asked = true
            assertEquals(4032 to 3024, w to h)
            pngBytes(2048, 1536)
        }
        assertTrue(asked)
        assertEquals(ImageKind.Png, out.kind)
    }

    @Test
    fun aShrunkPngStillOverTheByteLimitIsRetriedOnASmallerSide() = runTest {
        val sides = mutableListOf<Int>()
        val out = prepareImage(jpegBytes(4032, 3024)) { _, _, _, side ->
            sides += side
            if (side > 1536) ByteArray(MAX_IMAGE_BYTES + 10) else pngBytes(side, 1000)
        }
        assertEquals(listOf(2048, 1536), sides)
        assertEquals(ImageKind.Png, out.kind)
        assertEquals(PrepError.TooLarge, failure(jpegBytes(4032, 3024)) { _, _, _, _ -> ByteArray(MAX_IMAGE_BYTES + 10) })
    }

    @Test
    fun unknownBytesAndOversizedResultsAreRefused() = runTest {
        assertEquals(PrepError.Unsupported, failure(ByteArray(40) { 9 }, never))
        assertEquals(PrepError.TooLarge, failure(jpegBytes(100, 100, MAX_IMAGE_BYTES), never))
        assertEquals(PrepError.Failed, failure(pngBytes(5000, 5000)) { _, _, _, _ -> error("x") })
    }

    @Test
    fun resizeMathKeepsTheAspectAndTheLongestSide() {
        assertEquals(ImageSize(2048, 1536), fitWithin(4032, 3024, 2048))
        assertEquals(ImageSize(1536, 2048), fitWithin(3024, 4032, 2048))
        assertEquals(ImageSize(800, 600), fitWithin(800, 600, 2048))
        assertEquals(ImageSize(2048, 1), fitWithin(60000, 10, 2048))
    }

    @Test
    fun sampleSizeNeverGoesBelowTheTargetSide() {
        assertEquals(1, sampleSizeFor(3000, 2000, 2048))
        assertEquals(2, sampleSizeFor(4500, 3000, 2048))
        assertEquals(4, sampleSizeFor(9000, 6000, 2048))
        assertEquals(1, sampleSizeFor(800, 600, 2048))
    }
}

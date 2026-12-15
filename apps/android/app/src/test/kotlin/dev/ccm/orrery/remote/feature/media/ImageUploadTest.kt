package dev.ccm.orrery.remote.feature.media

import dev.ccm.orrery.remote.feature.media.domain.CHUNK_BYTES
import dev.ccm.orrery.remote.feature.media.domain.DeskFailure
import dev.ccm.orrery.remote.feature.media.domain.DeskReply
import dev.ccm.orrery.remote.feature.media.domain.IgnoreResult
import dev.ccm.orrery.remote.feature.media.domain.MAX_IMAGE_BYTES
import dev.ccm.orrery.remote.feature.media.domain.PutError
import dev.ccm.orrery.remote.feature.media.domain.PutFailure
import dev.ccm.orrery.remote.feature.media.domain.addInboxIgnore
import dev.ccm.orrery.remote.feature.media.domain.ignoresInbox
import dev.ccm.orrery.remote.feature.media.domain.joinRoot
import dev.ccm.orrery.remote.feature.media.domain.newUploadId
import dev.ccm.orrery.remote.feature.media.domain.putImage
import dev.ccm.orrery.remote.feature.media.domain.splitChunks
import dev.ccm.orrery.remote.feature.media.domain.withInboxIgnore
import kotlin.io.encoding.Base64
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class ImageUploadTest {
    private suspend fun putError(desk: FakeDesk, bytes: ByteArray = jpegBytes(10, 10)): PutError {
        try {
            putImage(desk, "r", bytes)
        } catch (error: PutFailure) {
            return error.error
        }
        fail("expected PutFailure")
        error("unreachable")
    }

    @Test
    fun chunksStayWithin384KbRawAnd512KbBase64() {
        val parts = splitChunks(ByteArray(CHUNK_BYTES * 2 + 5))
        assertEquals(listOf(CHUNK_BYTES, CHUNK_BYTES, 5), parts.map { it.size })
        assertTrue(Base64.Default.encode(parts.first()).length <= 512 * 1024)
        assertTrue(splitChunks(ByteArray(0)).isEmpty())
        assertEquals(1, splitChunks(ByteArray(CHUNK_BYTES)).size)
    }

    @Test
    fun putImageSendsOrderedChunksWithOneIdAndFlagsOnlyTheLast() = runTest {
        val desk = FakeDesk()
        val data = ByteArray(CHUNK_BYTES + 10) { (it % 251).toByte() }
        val result = putImage(desk, "D:\\proj", data, up = "abc")
        assertEquals("20260101-000000.jpg", result.name)
        val puts = desk.of("fs.put")
        assertEquals(listOf("0", "1"), puts.map { (it["seq"] as JsonPrimitive).content })
        assertEquals(listOf("false", "true"), puts.map { (it["last"] as JsonPrimitive).content })
        assertTrue(puts.all { (it["up"] as JsonPrimitive).content == "abc" && (it["root"] as JsonPrimitive).content == "D:\\proj" })
        val joined = Base64.Default.decode((puts[0]["b64"] as JsonPrimitive).content) + Base64.Default.decode((puts[1]["b64"] as JsonPrimitive).content)
        assertArrayEquals(data, joined)
    }

    @Test
    fun twoUploadsGetDifferentIds() {
        val ids = (1..50).map { newUploadId() }.toSet()
        assertEquals(50, ids.size)
        assertTrue(ids.all { Regex("^[a-z0-9]+$").matches(it) })
    }

    @Test
    fun aFailureInTheMiddleStopsSendingAndMapsTheCode() = runTest {
        val desk = FakeDesk().apply {
            failOn = 1
            failAt = DeskFailure("timeout")
        }
        assertEquals(PutError.Offline, putError(desk, ByteArray(CHUNK_BYTES * 3)))
        assertEquals(2, desk.of("fs.put").size)
    }

    @Test
    fun desktopErrorCodesMapToPutErrors() = runTest {
        for ((code, want) in listOf(
            "denied" to PutError.Denied,
            "order" to PutError.Order,
            "expired" to PutError.Expired,
            "size" to PutError.TooLarge,
            "image" to PutError.Image,
            "busy" to PutError.Busy,
            "weird" to PutError.Failed,
        )) {
            val desk = FakeDesk().apply {
                failOn = 0
                failAt = DeskFailure(code)
            }
            assertEquals(code, want, putError(desk))
        }
        val role = FakeDesk().apply {
            failOn = 0
            failAt = DeskFailure("denied", "role")
        }
        assertEquals(PutError.Role, putError(role))
    }

    @Test
    fun emptyAndOver8MbInputsNeverReachTheDesktop() = runTest {
        val desk = FakeDesk()
        assertEquals(PutError.Image, putError(desk, ByteArray(0)))
        assertEquals(PutError.TooLarge, putError(desk, ByteArray(MAX_IMAGE_BYTES + 1)))
        assertTrue(desk.calls.isEmpty())
    }

    @Test
    fun detectsAnExistingRuleAndAppendsOtherwise() {
        assertTrue(ignoresInbox("build/\n.orrery/inbox/\n"))
        assertTrue(ignoresInbox("/.orrery\n"))
        assertFalse(ignoresInbox("build/\n"))
        assertEquals(".orrery/inbox/\n", withInboxIgnore(""))
        assertEquals("a\n.orrery/inbox/\n", withInboxIgnore("a"))
        assertEquals("a\r\n.orrery/inbox/\r\n", withInboxIgnore("a\r\n", "\r\n"))
        assertEquals("D:\\proj\\.gitignore", joinRoot("D:\\proj\\", ".gitignore"))
        assertEquals("/home/p/.gitignore", joinRoot("/home/p", ".gitignore"))
    }

    @Test
    fun aMissingGitignoreIsCreatedWithASingleWrite() = runTest {
        val desk = FakeDesk()
        desk.replies["fs.read"] = DeskReply(buildJsonObject { put("kind", "missing") })
        desk.replies["fs.write"] = DeskReply(buildJsonObject { put("ok", true) })
        assertEquals(IgnoreResult.Added, addInboxIgnore(desk, "D:\\proj"))
        val write = desk.of("fs.write").single()
        assertEquals("D:\\proj\\.gitignore", (write["path"] as JsonPrimitive).content)
        assertEquals(".orrery/inbox/\n", (write["text"] as JsonPrimitive).content)
        assertFalse(write.containsKey("base"))
    }

    @Test
    fun anExistingFileKeepsItsTextEolAndBaseMtime() = runTest {
        val desk = FakeDesk()
        desk.replies["fs.read"] = DeskReply(
            buildJsonObject {
                put("kind", "text")
                put("text", "node_modules\r\n")
                put("eol", "crlf")
                put("mtimeMs", 5)
            },
        )
        desk.replies["fs.write"] = DeskReply(pending = true)
        assertEquals(IgnoreResult.Waiting, addInboxIgnore(desk, "/p"))
        val write = desk.of("fs.write").single()
        assertEquals("node_modules\r\n.orrery/inbox/\r\n", (write["text"] as JsonPrimitive).content)
        assertEquals("5", (write["base"] as JsonPrimitive).content)
    }

    @Test
    fun aFileThatAlreadyIgnoresTheInboxIsNotWritten() = runTest {
        val desk = FakeDesk()
        desk.replies["fs.read"] = DeskReply(buildJsonObject { put("kind", "text"); put("text", ".orrery/\n"); put("mtimeMs", 1) })
        assertEquals(IgnoreResult.Already, addInboxIgnore(desk, "/p"))
        assertTrue(desk.of("fs.write").isEmpty())
    }

    @Test
    fun anUnreadableGitignoreIsNeverOverwritten() = runTest {
        val desk = FakeDesk()
        desk.replies["fs.read"] = DeskReply(buildJsonObject { put("kind", "binary") })
        try {
            addInboxIgnore(desk, "/p")
            fail("expected DeskFailure")
        } catch (error: DeskFailure) {
            assertNull(error.detail)
        }
        assertTrue(desk.of("fs.write").isEmpty())
    }
}

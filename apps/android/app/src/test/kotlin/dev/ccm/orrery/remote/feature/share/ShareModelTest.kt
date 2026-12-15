package dev.ccm.orrery.remote.feature.share

import dev.ccm.orrery.remote.feature.share.domain.MAX_SHARE_FILE_BYTES
import dev.ccm.orrery.remote.feature.share.domain.MAX_SHARE_IMAGE_BYTES
import dev.ccm.orrery.remote.feature.share.domain.MAX_SHARE_TEXT_BYTES
import dev.ccm.orrery.remote.feature.share.domain.RawShare
import dev.ccm.orrery.remote.feature.share.domain.SECRET_MASK
import dev.ccm.orrery.remote.feature.share.domain.ShareIssue
import dev.ccm.orrery.remote.feature.share.domain.ShareKind
import dev.ccm.orrery.remote.feature.share.domain.ShareParse
import dev.ccm.orrery.remote.feature.share.domain.SharedContent
import dev.ccm.orrery.remote.feature.share.domain.classifyShare
import dev.ccm.orrery.remote.feature.share.domain.findSecrets
import dev.ccm.orrery.remote.feature.share.domain.fitText
import dev.ccm.orrery.remote.feature.share.domain.maskSecrets
import dev.ccm.orrery.remote.feature.share.domain.planShare
import dev.ccm.orrery.remote.feature.share.domain.quoteSharedPath
import dev.ccm.orrery.remote.feature.share.domain.sharePanes
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ShareModelTest {
    private fun ok(raw: RawShare) = (classifyShare(raw) as ShareParse.Ok).content

    private fun fail(raw: RawShare) = (classifyShare(raw) as ShareParse.Fail).issue

    private val png = byteArrayOf(0x89.toByte(), 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0)
    private val jpeg = byteArrayOf(0xFF.toByte(), 0xD8.toByte(), 0xFF.toByte(), 0xE0.toByte())

    @Test
    fun textAndUrlAreTrimmedAndTold() {
        val text = ok(RawShare(type = "text", text = "  hello world \n"))
        assertEquals(ShareKind.Text, text.kind)
        assertEquals("hello world", text.text)
        val url = ok(RawShare(type = "text", text = " https://example.com/a?b=1 ", subject = " Title "))
        assertEquals(ShareKind.Url, url.kind)
        assertEquals("Title", url.subject)
        assertEquals("Title\nhttps://example.com/a?b=1", planShare(url, true).text)
        assertEquals("https://x.io", planShare(ok(RawShare(type = "text", text = "https://x.io", subject = "https://x.io")), true).text)
    }

    @Test
    fun badInputsMapToIssues() {
        assertEquals(ShareIssue.Empty, fail(RawShare(type = "text", text = "   ")))
        assertEquals(ShareIssue.TooLarge, fail(RawShare(error = "tooLarge")))
        assertEquals(ShareIssue.Unsupported, fail(RawShare(error = "failed")))
        assertEquals(ShareIssue.Unsupported, fail(RawShare(type = "video")))
        assertEquals(ShareIssue.Empty, fail(RawShare(type = "image", bytes = ByteArray(0))))
        assertEquals(ShareIssue.Unsupported, fail(RawShare(type = "image", bytes = byteArrayOf(1, 2, 3, 4))))
        assertEquals(ShareIssue.TooLarge, fail(RawShare(type = "image", bytes = ByteArray(MAX_SHARE_IMAGE_BYTES + 1).also { png.copyInto(it) })))
        assertEquals(ShareIssue.TooLarge, fail(RawShare(type = "file", bytes = ByteArray(MAX_SHARE_FILE_BYTES + 1) { 'a'.code.toByte() })))
        assertEquals(ShareIssue.Unsupported, fail(RawShare(type = "file", bytes = byteArrayOf(65, 0, 66))))
        assertEquals(ShareIssue.Empty, fail(RawShare(type = "file", bytes = "  \n".toByteArray())))
    }

    @Test
    fun imagesAcceptPngAndJpeg() {
        assertEquals(ShareKind.Image, ok(RawShare(type = "image", bytes = png, name = "a.png")).kind)
        assertEquals(ShareKind.Image, ok(RawShare(type = "image", bytes = jpeg)).kind)
        assertEquals("", planShare(ok(RawShare(type = "image", bytes = png)), true).text)
    }

    @Test
    fun fileIsFencedWithItsNameAndLongerFenceWhenNeeded() {
        val file = ok(RawShare(type = "file", name = "log.txt", bytes = "line1\nline2\n".toByteArray()))
        assertEquals("log.txt\n```\nline1\nline2\n```", planShare(file, true).text)
        val nested = ok(RawShare(type = "file", bytes = "a ``` b".toByteArray()))
        assertEquals("````\na ``` b\n````", planShare(nested, true).text)
    }

    @Test
    fun secretsAreFoundMergedAndMasked() {
        val key = "AKIA" + "ABCDEFGHIJKLMNOP"
        val text = "id $key and password=hunter2hunter2 and Bearer abcdefghijklmnopqrstuvwxyz0123"
        val hits = findSecrets(text)
        assertEquals(3, hits.size)
        val masked = maskSecrets(text, hits)
        assertFalse(masked.contains(key))
        assertFalse(masked.contains("hunter2hunter2"))
        assertEquals(3, masked.split(SECRET_MASK).size - 1)
        assertTrue(masked.startsWith("id $SECRET_MASK and password="))
        assertTrue(findSecrets("nothing here").isEmpty())
        val key2 = findSecrets("-----BEGIN RSA PRIVATE KEY-----\nabc\n-----END RSA PRIVATE KEY-----")
        assertEquals(1, key2.size)
    }

    @Test
    fun planKeepsSecretsWhenTheOwnerTurnsMaskingOff() {
        val content = SharedContent(ShareKind.Text, text = "token: abcdef123456")
        val masked = planShare(content, dropSecrets = true)
        val raw = planShare(content, dropSecrets = false)
        assertEquals(1, masked.secrets)
        assertTrue(masked.text.contains(SECRET_MASK))
        assertEquals("token: abcdef123456", raw.text)
    }

    @Test
    fun longTextIsCutAtThirtyTwoKbAndFileKeepsTheTail() {
        val head = fitText("x".repeat(MAX_SHARE_TEXT_BYTES + 10))
        assertTrue(head.truncated)
        assertEquals(MAX_SHARE_TEXT_BYTES, head.text.length)
        val tail = fitText("a".repeat(MAX_SHARE_TEXT_BYTES) + "END", keepTail = true)
        assertTrue(tail.text.endsWith("END"))
        val multi = fitText("é".repeat(MAX_SHARE_TEXT_BYTES))
        assertTrue(multi.truncated)
        assertFalse(multi.text.contains('\uFFFD'))
        assertFalse(fitText("short").truncated)
    }

    @Test
    fun quotedPathOnlyWhenItHasSpaces() {
        assertEquals("a/b.png", quoteSharedPath("a/b.png"))
        assertEquals("\"a b/c.png\"", quoteSharedPath("a b/c.png"))
    }

    @Test
    fun panesAreAgentTermsOfChatMachinesWithProjectRoot() {
        val tabs = buildJsonArray {
            add(
                buildJsonObject {
                    put("key", "t1")
                    put("project", "C:\\p")
                    put(
                        "panes",
                        buildJsonArray {
                            add(buildJsonObject { put("key", "a"); put("kind", "term"); put("agent", "claude"); put("title", "Claude"); put("branch", "main") })
                            add(buildJsonObject { put("key", "b"); put("kind", "term"); put("cwd", "C:\\x") })
                            add(buildJsonObject { put("key", "c"); put("kind", "web"); put("agent", "codex") })
                            add(buildJsonObject { put("key", "d"); put("agent", "codex"); put("cwd", "C:\\d") })
                        },
                    )
                },
            )
        }
        val panes = sharePanes(tabs, chatEnabled = true)
        assertEquals(listOf("a", "d"), panes.map { it.key })
        assertEquals("C:\\p", panes.first().root)
        assertEquals("main", panes.first().branch)
        assertTrue(sharePanes(tabs, chatEnabled = false).isEmpty())
        assertNull(sharePanes(buildJsonArray { add(buildJsonObject { put("key", "t"); put("panes", buildJsonArray { add(buildJsonObject { put("key", "z"); put("agent", "codex") }) }) }) }, true).first().root)
    }
}

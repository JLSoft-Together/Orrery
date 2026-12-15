package dev.ccm.orrery.remote.feature.update

import dev.ccm.orrery.remote.feature.update.domain.InstallMark
import dev.ccm.orrery.remote.feature.update.domain.ReleaseApk
import dev.ccm.orrery.remote.feature.update.domain.ReleaseInfo
import dev.ccm.orrery.remote.feature.update.domain.UPDATE_PAGE_URL
import dev.ccm.orrery.remote.feature.update.domain.cleanVersion
import dev.ccm.orrery.remote.feature.update.domain.compareVersions
import dev.ccm.orrery.remote.feature.update.domain.effectiveVersion
import dev.ccm.orrery.remote.feature.update.domain.isAllowedDownload
import dev.ccm.orrery.remote.feature.update.domain.isNewerVersion
import dev.ccm.orrery.remote.feature.update.domain.parseDigest
import dev.ccm.orrery.remote.feature.update.domain.parseRelease
import dev.ccm.orrery.remote.feature.update.domain.releaseFromJson
import dev.ccm.orrery.remote.feature.update.domain.releaseToJsonString
import dev.ccm.orrery.remote.feature.update.domain.settleMarks
import dev.ccm.orrery.remote.feature.update.domain.shortNotes
import dev.ccm.orrery.remote.feature.update.domain.shouldCheck
import kotlinx.serialization.json.Json
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private const val SHA = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

fun releaseJson(
    tag: String = "v4.2.0",
    body: String = "## Fixes\n- one\n- **two**",
    assets: String = """[{"name":"Orrery-Remote-4.2.0.apk","size":48000000,"browser_download_url":"https://github.com/JLSoft-Together/Orrery/releases/download/v4.2.0/Orrery-Remote-4.2.0.apk","digest":"sha256:$SHA"}]""",
    extra: String = "",
): String = """{"tag_name":"$tag","body":${Json.encodeToString(kotlinx.serialization.serializer<String>(), body)},"html_url":"https://github.com/JLSoft-Together/Orrery/releases/tag/$tag","assets":$assets$extra}"""

class UpdateRulesTest {
    @Test
    fun versionsParseCompareAndClean() {
        assertEquals("4.2.0", cleanVersion("v4.2"))
        assertEquals("4.2.1", cleanVersion("4.2.1-beta+3"))
        assertNull(cleanVersion("latest"))
        assertEquals(-1, compareVersions("4.1.9", "4.2.0"))
        assertEquals(0, compareVersions("x", "4.2.0"))
        assertTrue(isNewerVersion("v4.10.0", "4.9.9"))
        assertFalse(isNewerVersion("4.2.0", "4.2.0"))
        assertFalse(isNewerVersion("junk", "4.2.0"))
    }

    @Test
    fun downloadHostRules() {
        assertTrue(isAllowedDownload("https://github.com/a/b/releases/download/v1/x.apk"))
        assertTrue(isAllowedDownload("https://objects.githubusercontent.com/x"))
        assertFalse(isAllowedDownload("http://github.com/x"))
        assertFalse(isAllowedDownload("https://evil.com/github.com"))
        assertFalse(isAllowedDownload("https://user@github.com/x"))
        assertFalse(isAllowedDownload("https://notgithub.com/x"))
    }

    @Test
    fun digestParsing() {
        assertEquals(SHA, parseDigest("sha256:${SHA.uppercase()}"))
        assertNull(parseDigest("sha1:abc"))
        assertNull(parseDigest(null))
    }

    @Test
    fun releaseParsedWithExactApkAndNotes() {
        val release = parseRelease(Json.parseToJsonElement(releaseJson()))!!
        assertEquals("4.2.0", release.version)
        assertEquals("Fixes\n- one\n- two", release.notes)
        assertEquals(SHA, release.apk!!.sha256)
        assertTrue(release.apk!!.installable)
        assertEquals("https://github.com/JLSoft-Together/Orrery/releases/tag/v4.2.0", release.page)
    }

    @Test
    fun draftPrereleaseAndBadTagAreRejected() {
        assertNull(parseRelease(Json.parseToJsonElement(releaseJson(extra = ",\"draft\":true"))))
        assertNull(parseRelease(Json.parseToJsonElement(releaseJson(extra = ",\"prerelease\":true"))))
        assertNull(parseRelease(Json.parseToJsonElement(releaseJson(tag = "nightly"))))
        assertNull(parseRelease(Json.parseToJsonElement("[]")))
    }

    @Test
    fun apkPickPrefersExactNameAndSkipsBadAssets() {
        val assets = """[
            {"name":"Orrery-Remote-9.9.9.apk","size":10,"browser_download_url":"https://github.com/x/y/a.apk"},
            {"name":"other.apk","size":10,"browser_download_url":"https://github.com/x/y/b.apk"},
            {"name":"Orrery-Remote-4.2.0.apk","size":2000000000,"browser_download_url":"https://github.com/x/y/c.apk"},
            {"name":"Orrery-Remote-4.2.0.apk","size":20,"browser_download_url":"https://evil.com/d.apk"},
            {"name":"Orrery-Remote-4.2.0.apk","size":30,"browser_download_url":"https://github.com/x/y/e.apk"}]"""
        val release = parseRelease(Json.parseToJsonElement(releaseJson(assets = assets)))!!
        assertEquals(30L, release.apk!!.size)
        val loose = parseRelease(Json.parseToJsonElement(releaseJson(assets = assets.replace("\"Orrery-Remote-4.2.0.apk\"", "\"Orrery-Remote-4.2.1.apk\""))))!!
        assertEquals(10L, loose.apk!!.size)
        val none = parseRelease(Json.parseToJsonElement(releaseJson(assets = "[]")))!!
        assertNull(none.apk)
        val bare = """[{"name":"Orrery-Remote-4.2.0.apk","size":30,"browser_download_url":"https://github.com/x/y/e.apk"}]"""
        assertFalse(parseRelease(Json.parseToJsonElement(releaseJson(assets = bare)))!!.apk!!.installable)
    }

    @Test
    fun pageFallsBackWhenHostIsNotGithub() {
        val raw = releaseJson().replace("https://github.com/JLSoft-Together/Orrery/releases/tag/v4.2.0", "https://evil.com/x")
        assertEquals(UPDATE_PAGE_URL, parseRelease(Json.parseToJsonElement(raw))!!.page)
    }

    @Test
    fun notesAreShortenedByLinesAndChars() {
        val many = (1..20).joinToString("\n") { "line $it" }
        assertEquals(8, shortNotes(many).lines().size)
        val long = shortNotes("x".repeat(700))
        assertTrue(long.endsWith("..."))
        assertEquals(603, long.length)
        assertEquals("", shortNotes("\n\n  \n"))
    }

    @Test
    fun checkSchedule() {
        assertTrue(shouldCheck(1_000, null))
        assertFalse(shouldCheck(1_000, 0))
        assertTrue(shouldCheck(12 * 3_600_000L, 0))
        assertTrue(shouldCheck(0, 500))
    }

    @Test
    fun marksSettle() {
        val pending = InstallMark("4.3.0", SHA, at = 1_000)
        val installed = InstallMark("4.1.0", SHA, at = 10)
        assertEquals(installed, settleMarks(installed, null, null, 5_000).installed)
        assertEquals(pending, settleMarks(installed, pending, updateTime = 1_500, now = 2_000).installed)
        assertNull(settleMarks(installed, pending, updateTime = 1_500, now = 2_000).pending)
        assertEquals(pending, settleMarks(installed, pending, updateTime = 500, now = 2_000).pending)
        assertNull(settleMarks(installed, pending, updateTime = 500, now = 1_000 + 25 * 3_600_000L).pending)
        assertEquals(installed, settleMarks(installed, pending.copy(version = "4.0.0"), updateTime = 1_500, now = 2_000).installed)
        assertEquals("4.3.0", effectiveVersion("4.2.0", "4.3.0"))
        assertEquals("4.2.0", effectiveVersion("4.2.0", "4.1.0"))
        assertEquals(pending, InstallMark.decode(pending.encode()))
        assertNull(InstallMark.decode("{"))
    }

    @Test
    fun releaseJsonRoundTripAndValidation() {
        val release = ReleaseInfo("4.2.0", "notes", "https://github.com/a/b/releases/tag/v4.2.0", ReleaseApk("Orrery-Remote-4.2.0.apk", 5, "https://github.com/a/b/x.apk", SHA))
        assertEquals(release, releaseFromJson(releaseToJsonString(release)))
        val noApk = release.copy(apk = null)
        assertEquals(noApk, releaseFromJson(releaseToJsonString(noApk)))
        val noSha = release.copy(apk = release.apk!!.copy(sha256 = null))
        assertEquals(noSha, releaseFromJson(releaseToJsonString(noSha)))
        assertNull(releaseFromJson(releaseToJsonString(release).replace("github.com/a/b/releases", "evil.com/a")))
        assertNull(releaseFromJson("garbage"))
        assertNull(releaseFromJson(releaseToJsonString(release).replace("https://github.com/a/b/x.apk", "https://evil.com/x.apk"))!!.apk)
    }
}

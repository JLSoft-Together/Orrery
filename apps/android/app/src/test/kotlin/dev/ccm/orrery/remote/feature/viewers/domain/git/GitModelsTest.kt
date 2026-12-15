package dev.ccm.orrery.remote.feature.viewers.domain.git

import dev.ccm.orrery.remote.feature.viewers.domain.ChangeEntry
import java.time.ZoneOffset
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class GitModelsTest {
    private fun commit(hash: String, vararg parents: String, refs: String = "", subject: String = "s"): JsonObject = buildJsonObject {
        put("hash", hash)
        put("parents", buildJsonArray { parents.forEach { add(JsonPrimitive(it)) } })
        put("author", "Ann")
        put("time", 1_700_000_000)
        put("refs", refs)
        put("subject", subject)
    }

    @Test
    fun logPageParsesCommitsAndSkipsRowsWithoutHash() {
        val page = LogPageData.parse(
            buildJsonObject {
                put("commits", JsonArray(listOf(commit("abcdef1234567", "p1", "p2", refs = "HEAD -> main, tag: v1"), buildJsonObject { put("subject", "x") })))
                put("more", true)
            },
        )
        assertEquals(1, page.commits.size)
        assertTrue(page.more)
        val c = page.commits[0]
        assertEquals("abcdef1", c.shortHash)
        assertTrue(c.merge)
        assertEquals(listOf("HEAD -> main", "tag: v1"), c.decorations)
        assertEquals(1_700_000_000L, c.time)
    }

    @Test
    fun refsInfoFlattensRemotesAndReadsHead() {
        val info = RefsInfo.parse(
            buildJsonObject {
                put("head", buildJsonObject { put("branch", "main") })
                put(
                    "local",
                    buildJsonArray {
                        add(buildJsonObject { put("ref", "refs/heads/main"); put("name", "main"); put("upstream", "origin/main"); put("ahead", 2); put("behind", 1) })
                        add(buildJsonObject { put("ref", "refs/heads/old"); put("gone", true) })
                        add(buildJsonObject { put("name", "no-ref") })
                    },
                )
                put(
                    "remotes",
                    buildJsonArray {
                        add(buildJsonObject { put("refs", buildJsonArray { add(buildJsonObject { put("ref", "refs/remotes/origin/main"); put("name", "origin/main") }) }) })
                    },
                )
                put("tags", buildJsonArray { add(buildJsonObject { put("ref", "refs/tags/v1") }) })
            },
        )
        assertEquals("main", info.head)
        assertEquals(2, info.local.size)
        assertEquals(2, info.local[0].ahead)
        assertTrue(info.local[1].gone)
        assertEquals("old", info.local[1].ref.substringAfterLast('/'))
        assertEquals(listOf(NamedRef("refs/remotes/origin/main", "origin/main")), info.remotes)
        assertEquals("refs/tags/v1", info.tags.single().name)
    }

    @Test
    fun refsInfoWithoutHeadIsNull() {
        assertNull(RefsInfo.parse(buildJsonObject { }).head)
    }

    @Test
    fun commitDetailParsesFilesAndStats() {
        val detail = CommitDetail.parse(
            buildJsonObject {
                put("hash", "abcdef1234")
                put("author", "Ann")
                put("message", "fix it")
                put("authorTime", 5)
                put(
                    "files",
                    buildJsonArray {
                        add(buildJsonObject { put("path", "a.kt"); put("kind", "added"); put("added", 3); put("removed", 0) })
                        add(buildJsonObject { put("path", "b.png"); put("binary", true) })
                    },
                )
            },
        )
        assertEquals("abcdef1", detail.shortHash)
        assertEquals(2, detail.files.size)
        assertEquals(3, detail.files[0].added)
        assertTrue(detail.files[1].binary)
        assertEquals("modified", detail.files[1].kind)
    }

    @Test
    fun pushPreviewDefaultsRemoteToOrigin() {
        val preview = PushPreview.parse(buildJsonObject { put("local", "feat"); put("branch", "feat"); put("exists", false) })
        assertEquals("origin/feat", preview.target)
        assertFalse(preview.hasUpstream)
        val fields = pushFields(preview, "/r", "refs/heads/feat")
        assertEquals("true", (fields["setUpstream"] as JsonPrimitive).content)
        assertEquals("origin", (fields["remote"] as JsonPrimitive).content)
    }

    @Test
    fun commitNeedsStagedFilesAndAMessage() {
        val staged = listOf(ChangeEntry("a", "modified", "M", "."))
        assertTrue(canCommit(staged, " fix "))
        assertFalse(canCommit(staged, "   "))
        assertFalse(canCommit(emptyList(), "fix"))
    }

    @Test
    fun logQueryCarriesSkipAndNullFilters() {
        val fields = logPageFields("/r", 40)
        val query = fields["query"] as JsonObject
        assertEquals("40", (query["skip"] as JsonPrimitive).content)
        assertEquals("null", (query["branch"] as JsonPrimitive).content)
        assertEquals(0, (query["paths"] as JsonArray).size)
    }

    @Test
    fun branchCreateSendsNullBaseWhenDetached() {
        val fields = branchCreateFields("/r", "feat", null)
        assertEquals("null", (fields["base"] as JsonPrimitive).content)
        assertEquals("false", (fields["checkout"] as JsonPrimitive).content)
    }

    @Test
    fun ageBucketsAndDateFallback() {
        val now = 1_700_000_000L
        assertEquals(Age.Now, ageOf(now, now - 30))
        assertEquals(Age.Minutes(5), ageOf(now, now - 300))
        assertEquals(Age.Hours(3), ageOf(now, now - 3 * 3600 - 10))
        assertEquals(Age.Days(13), ageOf(now, now - 13 * 86_400L - 5))
        assertEquals(Age.Date("2023-10-25"), ageOf(now, now - 20 * 86_400L, ZoneOffset.UTC))
    }
}

package dev.ccm.orrery.remote.feature.viewers.domain

import dev.ccm.orrery.remote.feature.viewers.domain.diff.AgentPane
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffDoc
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffKind
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffRow
import dev.ccm.orrery.remote.feature.viewers.domain.diff.LineRef
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewComment
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewDraft
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewSendStep
import dev.ccm.orrery.remote.feature.viewers.domain.diff.agentPanes
import dev.ccm.orrery.remote.feature.viewers.domain.diff.buildReviewPrompt
import dev.ccm.orrery.remote.feature.viewers.domain.diff.lineRef
import dev.ccm.orrery.remote.feature.viewers.domain.diff.parseDiff
import dev.ccm.orrery.remote.feature.viewers.domain.diff.parseDiffDoc
import dev.ccm.orrery.remote.feature.viewers.domain.diff.reviewKey
import dev.ccm.orrery.remote.feature.viewers.domain.diff.reviewSendStep
import dev.ccm.orrery.remote.feature.viewers.domain.diff.rowsFor
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DiffReviewModelTest {
    private val sample = "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1,3 +1,3 @@\n a\n-b\n+c\n d\n"

    @Test
    fun parsesHunkLinesWithNumbers() {
        val lines = parseDiff(sample)
        assertEquals(listOf(DiffKind.Hunk, DiffKind.Ctx, DiffKind.Del, DiffKind.Add, DiffKind.Ctx), lines.map { it.kind })
        assertEquals(2, lines[2].oldNo)
        assertEquals(2, lines[3].newNo)
        assertEquals(LineRef(true, 2), lineRef(lines[2]))
        assertEquals(LineRef(false, 2), lineRef(lines[3]))
        assertNull(lineRef(lines[0]))
    }

    @Test
    fun docKindsFollowTheFlags() {
        assertEquals(DiffDoc.Binary, parseDiffDoc(buildJsonObject { put("binary", true) }))
        assertEquals(DiffDoc.TooLarge, parseDiffDoc(buildJsonObject { put("tooLarge", true) }))
        assertEquals(DiffDoc.Empty, parseDiffDoc(buildJsonObject { put("text", " ") }))
        val doc = parseDiffDoc(buildJsonObject { put("text", sample) }) as DiffDoc.Text
        assertEquals(1, doc.stats.added)
        assertEquals(1, doc.stats.removed)
    }

    @Test
    fun longContextRunsFoldAndOpenOnDemand() {
        val body = (1..40).joinToString("\n") { " line$it" }
        val lines = parseDiff("@@ -1,40 +1,40 @@\n$body\n+tail\n")
        val folded = rowsFor(lines, emptySet(), emptySet())
        val fold = folded.filterIsInstance<DiffRow.Fold>().single()
        assertTrue(fold.count > 4)
        val opened = rowsFor(lines, setOf(fold.start), emptySet())
        assertTrue(opened.none { it is DiffRow.Fold })
    }

    @Test
    fun hugeHunksCollapseUntilOpened() {
        val body = (1..100).joinToString("\n") { "+n$it" }
        val lines = parseDiff("@@ -0,0 +1,100 @@\n$body\n")
        val rows = rowsFor(lines, emptySet(), emptySet())
        val hunk = rows.filterIsInstance<DiffRow.HunkFold>().single()
        assertEquals(100, hunk.count)
        assertTrue(rowsFor(lines, emptySet(), setOf(hunk.start)).none { it is DiffRow.HunkFold })
    }

    @Test
    fun draftRoundTripsAndDropsBlankComments() {
        val draft = ReviewDraft().put(ReviewComment("a.kt", false, 3, "val x", " fix it ")).put(ReviewComment("a.kt", true, 1, "old", "   ")).toggleReviewed("a.kt")
        assertEquals(1, draft.count)
        assertEquals("fix it", draft.at("a.kt", LineRef(false, 3))?.text)
        val back = ReviewDraft.decode(draft.encode())
        assertEquals(draft.comments, back.comments)
        assertEquals(setOf("a.kt"), back.reviewed)
        assertTrue(ReviewDraft.decode("not json").isEmpty)
        assertEquals("review.draft.v1.m|C:\\r", reviewKey("m", "C:\\r"))
    }

    @Test
    fun sendingClearsCommentsAndReviewedMarks() {
        val c = ReviewComment("a.kt", false, 3, "x", "note")
        val draft = ReviewDraft().put(c).toggleReviewed("a.kt")
        val cleared = draft.withoutIds(listOf(c.id))
        assertEquals(0, cleared.count)
        assertTrue(cleared.reviewed.isEmpty())
    }

    @Test
    fun promptKeepsOrderAndReportsWhatDidNotFit() {
        val a = ReviewComment("b.kt", false, 2, "two", "second")
        val b = ReviewComment("a.kt", false, 9, "nine", "first")
        val prompt = buildReviewPrompt(listOf(a, b), "HEAD")
        assertTrue(prompt.text.startsWith("HEAD\n\na.kt:9\n> nine\nfirst"))
        assertEquals(listOf(b.id, a.id), prompt.included)
        assertEquals(0, prompt.left)
        val tight = buildReviewPrompt(listOf(a, b), "HEAD", limit = 30)
        assertEquals(listOf(b.id), tight.included)
        assertEquals(1, tight.left)
    }

    private fun tabs(vararg panes: Triple<String, String?, String?>): JsonArray = buildJsonArray {
        add(
            buildJsonObject {
                put("key", "t1")
                put(
                    "panes",
                    buildJsonArray {
                        for ((key, agent, cwd) in panes) {
                            add(
                                buildJsonObject {
                                    put("key", key)
                                    put("kind", "term")
                                    if (agent != null) put("agent", agent)
                                    if (cwd != null) put("cwd", cwd)
                                },
                            )
                        }
                    },
                )
            },
        )
    }

    @Test
    fun agentPanesKeepAgentsInTheProject() {
        val found = agentPanes(tabs(Triple("p1", "claude", "C:\\work\\alpha"), Triple("p2", null, "C:\\work\\alpha"), Triple("p3", "codex", "C:\\other")), "C:/work/alpha")
        assertEquals(listOf("p1"), found.map { it.key })
    }

    @Test
    fun sendStepFollowsRoleAndPaneCount() {
        val one = AgentPane("t", "p1", "a", null, null)
        val two = AgentPane("t", "p2", "b", null, null)
        assertEquals(ReviewSendStep.Empty, reviewSendStep(0, DeviceRole.Full, listOf(one)))
        assertEquals(ReviewSendStep.Denied(RoleNeed.Chat), reviewSendStep(1, DeviceRole.View, listOf(one)))
        assertEquals(ReviewSendStep.NoAgent, reviewSendStep(1, DeviceRole.Chat, emptyList()))
        assertEquals(ReviewSendStep.Deliver(one), reviewSendStep(1, DeviceRole.Chat, listOf(one)))
        assertEquals(ReviewSendStep.Pick(listOf(one, two)), reviewSendStep(1, DeviceRole.Full, listOf(one, two)))
    }
}

package dev.ccm.orrery.remote.feature.workspace.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class WorkspaceModelTest {
    @Test
    fun panesFollowLeavesOfTree() {
        val raw = tab(
            "t1",
            listOf(pane("b"), pane("a"), pane("c")),
            tree = split("row", 0.4, leaf("a"), split("col", 0.5, leaf("c"), leaf("b"))),
        )
        val parsed = TabInfo.parse(raw)!!
        assertEquals(listOf("a", "c", "b"), parsed.panes.map { it.key })
        assertEquals(listOf("a", "c", "b"), parsed.tree!!.leaves)
    }

    @Test
    fun panesMissingFromTreeStayAtEnd() {
        val parsed = TabInfo.parse(tab("t1", listOf(pane("a"), pane("x")), tree = leaf("a")))!!
        assertEquals(listOf("a", "x"), parsed.panes.map { it.key })
    }

    @Test
    fun projectsGroupTabsAndFloatNeedsFirst() {
        val model = WorkspaceModel.parse(
            workspace(
                listOf(
                    tab("t1", listOf(pane("a")), project = "C:\\work\\alpha"),
                    tab("t2", listOf(pane("b", rail = "asked")), project = "C:\\work\\beta"),
                    tab("t3", listOf(pane("c")), project = "C:\\work\\alpha"),
                    tab("t4", listOf(pane("d"))),
                ),
            ),
        )
        val projects = model.projects
        assertEquals(listOf("beta", "alpha", null), projects.map { it.name })
        assertEquals(listOf("t1", "t3"), projects[1].tabs.map { it.key })
        assertEquals(1, projects[0].needsCount)
    }

    @Test
    fun badInputNeverThrows() {
        assertTrue(WorkspaceModel.parse(null).tabs.isEmpty())
        val junk = buildJsonObject {
            put(
                "tabs",
                JsonArray(
                    listOf(
                        JsonPrimitive(1),
                        buildJsonObject { put("key", JsonPrimitive(5)) },
                        buildJsonObject {
                            put("key", JsonPrimitive("ok"))
                            put("panes", JsonPrimitive("nope"))
                            put("tree", JsonPrimitive(3))
                        },
                    ),
                ),
            )
        }
        assertEquals(listOf("ok"), WorkspaceModel.parse(junk).tabs.map { it.key })
        assertNull(LayoutNode.parse(buildJsonObject { put("dir", JsonPrimitive("row")) }))
    }

    @Test
    fun aliasesRenamePanes() {
        val model = WorkspaceModel.parse(workspace(listOf(tab("t", listOf(pane("a"), pane("b")))))).withAliases(mapOf("t-a" to "Mine"))
        assertEquals(listOf("Mine", "b"), model.tabs[0].panes.map { it.title })
    }

    @Test
    fun ratioIsClamped() {
        val node = LayoutNode.parse(split("col", 5.0, leaf("a"), leaf("b"))) as LayoutNode.Split
        assertEquals(0.9, node.ratio, 0.0)
        assertEquals(Axis.Col, node.axis)
    }

    @Test
    fun displayNamePrefersNameThenProjectThenFirstPane() {
        assertEquals("N", TabInfo.parse(tab("k", listOf(pane("a")), project = "/x/y", name = "N"))!!.displayName)
        assertEquals("y", TabInfo.parse(tab("k", listOf(pane("a")), project = "/x/y/"))!!.displayName)
        assertEquals("T", TabInfo.parse(tab("k", listOf(pane("a", title = "T"))))!!.displayName)
        assertEquals("k", TabInfo.parse(tab("k", emptyList()))!!.displayName)
    }

    @Test
    fun paneFlags() {
        val p = PaneInfo.parse(pane("a", rail = "asked", agent = "codex"))!!
        assertTrue(p.needsUser && p.isAsked && p.isAgent && p.canAttach)
        assertFalse(PaneInfo.parse(pane("b", agent = "shell"))!!.isAgent)
        assertFalse(PaneInfo.parse(pane("c", sessionId = null))!!.canAttach)
        assertEquals(Rail.Idle, PaneInfo.parse(pane("d", rail = "weird"))!!.rail)
    }

    @Test
    fun questionIsCut() {
        val raw = buildJsonObject {
            put("key", JsonPrimitive("a"))
            put("question", JsonPrimitive("x".repeat(500)))
        }
        assertEquals(QUESTION_MAX, PaneInfo.parse(raw)!!.question!!.length)
    }

    @Test
    fun inboxOrdersAskedBeforeWaitingBeforeDone() {
        val model = WorkspaceModel.parse(
            workspace(
                listOf(
                    tab(
                        "t1",
                        listOf(
                            pane("a", attention = "done", rail = "done"),
                            pane("b", attention = "waiting"),
                            pane("c", rail = "asked"),
                            pane("d"),
                        ),
                    ),
                ),
            ),
        )
        assertEquals(listOf("c", "b", "a"), buildInboxRows(model).map { it.pane.key })
    }

    @Test
    fun inboxModeUsesPaneInboxReason() {
        val model = WorkspaceModel.parse(
            workspace(listOf(tab("t", listOf(pane("a", inbox = "note"), pane("b", inbox = "menu"), pane("c")))), inbox = true),
        )
        assertEquals(listOf("b", "a"), buildInboxRows(model).map { it.pane.key })
    }
}

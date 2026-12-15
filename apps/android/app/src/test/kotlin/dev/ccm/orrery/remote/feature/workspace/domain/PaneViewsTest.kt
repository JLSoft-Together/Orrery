package dev.ccm.orrery.remote.feature.workspace.domain

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PaneViewsTest {
    private fun info(key: String, rail: String? = null, attention: String? = null, subagents: Int = 0, waitText: String? = null, agent: String? = "claude") =
        PaneInfo.parse(pane(key, rail = rail, attention = attention, subagents = subagents, waitText = waitText, agent = agent))!!

    @Test
    fun previewShowsStatusWhenNothingElse() {
        assertEquals(listOf("Idle"), previewLines(info("a"), null, null, "", "Idle"))
    }

    @Test
    fun previewShowsToolSubagentsAndWaitText() {
        val asked = info("a", rail = "asked", subagents = 2, waitText = "Run rm -rf?\n\nyes/no")
        assertEquals(
            listOf("Run rm -rf?", "yes/no", "● Bash, npm test", "✻ 2 subagents"),
            previewLines(asked, "Bash", "npm test", "2 subagents", "x"),
        )
    }

    @Test
    fun previewIgnoresWaitKeys() {
        assertEquals(listOf("S"), previewLines(info("a", rail = "asked", waitText = "permission"), null, null, "", "S"))
    }

    @Test
    fun missionFiltersMatchFlutter() {
        val needs = info("n", rail = "asked")
        val running = info("r", rail = "working")
        val done = info("d", attention = "done")
        val idle = info("i")
        assertTrue(matches(MissionFilter.Needs, needs) && !matches(MissionFilter.Needs, idle))
        assertTrue(matches(MissionFilter.Running, running))
        assertTrue(matches(MissionFilter.Done, done) && !matches(MissionFilter.Done, needs))
        assertTrue(matches(MissionFilter.Idle, idle))
        assertFalse(matches(MissionFilter.Idle, running) || matches(MissionFilter.Idle, done) || matches(MissionFilter.Idle, needs))
        assertTrue(listOf(needs, running, done, idle).all { matches(MissionFilter.All, it) })
    }

    @Test
    fun chipLabelsNumberDuplicates() {
        val panes = listOf(info("a"), info("b", agent = "codex"), info("c"))
        val label = { agent: String? -> if (agent == "codex") "Codex" else "Claude" }
        assertEquals(listOf("Claude 1", "Codex", "Claude 2"), paneChipLabels(panes, label))
    }

    @Test
    fun resolveTabKeepsThenNeedsThenFirst() {
        val model = WorkspaceModel.parse(workspace(listOf(tab("t1", listOf(pane("a"))), tab("t2", listOf(pane("b", rail = "asked"))))))
        assertEquals("t1", resolveTab(model, "t1")!!.key)
        assertEquals("t2", resolveTab(model, "gone")!!.key)
        assertEquals("t2", resolveTab(model, null)!!.key)
        assertNull(resolveTab(WorkspaceModel.Empty, null))
    }

    @Test
    fun resolvePaneAndIndex() {
        val t = TabInfo.parse(tab("t", listOf(pane("a"), pane("b", rail = "failed"), pane("c"))))!!
        assertEquals("c", resolvePane(t, "c")!!.key)
        assertEquals("b", resolvePane(t, null)!!.key)
        assertEquals(1, paneIndex(t, "zzz"))
        assertEquals(2, paneIndex(t, "c"))
    }

    @Test
    fun projectChoicesPutFavoritesFirstWithoutDuplicates() {
        val snapshot = buildJsonObject {
            put(
                "favorites",
                JsonArray(
                    listOf(
                        buildJsonObject { put("dir", JsonPrimitive("/w/a")); put("label", JsonPrimitive("Alpha")) },
                        buildJsonObject { put("dir", JsonPrimitive("/w/a")) },
                        buildJsonObject { put("dir", JsonPrimitive("/w/b")) },
                    ),
                ),
            )
        }
        val model = WorkspaceModel.parse(workspace(listOf(tab("t", listOf(pane("a")), project = "/w/c"), tab("u", listOf(pane("b")), project = "/w/a"))))
        assertEquals(
            listOf(ProjectChoice("/w/a", "Alpha", true), ProjectChoice("/w/b", "b", true), ProjectChoice("/w/c", "c", false)),
            projectChoices(snapshot, model),
        )
    }

    @Test
    fun factsReadMainAgentToolAndStatusSince() {
        val snapshot = buildJsonObject {
            put(
                "agents",
                JsonArray(
                    listOf(
                        buildJsonObject { put("terminalId", JsonPrimitive("t-a")); put("role", JsonPrimitive("subagent")); put("currentTool", JsonPrimitive("Read")) },
                        buildJsonObject {
                            put("terminalId", JsonPrimitive("t-a"))
                            put("role", JsonPrimitive("main"))
                            put("currentTool", JsonPrimitive("Bash"))
                            put("currentToolSummary", JsonPrimitive("npm test"))
                            put("currentToolStartedAt", JsonPrimitive("2026-11-12T09:00:00.000Z"))
                        },
                    ),
                ),
            )
            put(
                "terminals",
                JsonArray(listOf(buildJsonObject { put("id", JsonPrimitive("t-a")); put("statusSince", JsonPrimitive("2026-11-12T08:59:00.000Z")); put("alias", JsonPrimitive("Mine")) })),
            )
        }
        val facts = PaneFacts.of(snapshot, "t-a")
        assertEquals("Bash", facts.tool)
        assertEquals("npm test", facts.toolSummary)
        assertEquals(java.time.Instant.parse("2026-11-12T09:00:00Z").toEpochMilli(), facts.toolSinceMillis)
        assertEquals(java.time.Instant.parse("2026-11-12T08:59:00Z").toEpochMilli(), facts.statusSinceMillis)
        assertEquals("Mine", facts.alias)
        assertFalse(PaneFacts.of(snapshot, "other").hasTool)
        assertFalse(PaneFacts.of(null, "t-a").hasTool)
        assertEquals(mapOf("t-a" to "Mine"), sessionAliases(snapshot))
    }
}

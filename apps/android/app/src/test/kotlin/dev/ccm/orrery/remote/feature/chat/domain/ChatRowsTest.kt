package dev.ccm.orrery.remote.feature.chat.domain

import dev.ccm.orrery.remote.remote.store.ChatLast
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ChatRowsTest {
    private fun workspace() = ChatWorkspace.parse(
        workspaceJson(
            listOf(
                tabJson(
                    "t1",
                    listOf(
                        paneJson("a", title = "fix login", rail = "idle"),
                        paneJson("b", title = "dark mode", rail = "asked"),
                        paneJson("c", title = "dev", agent = null),
                        paneJson("f", title = "file", kind = "file", agent = null),
                    ),
                    project = "C:\\work\\api",
                ),
            ),
        ),
    )

    private fun terminal(id: String, at: String) = buildJsonObject { put("id", id); put("lastActivityAt", at) }

    @Test
    fun waitingFirstThenByLastActivityAndNonTerminalPanesLeftOut() {
        val snapshot = snapshotJson(
            terminals = listOf(
                terminal("t-a", "2026-11-20T09:00:00Z"),
                terminal("t-c", "2026-11-20T10:00:00Z"),
                terminal("t-b", "2026-11-20T08:00:00Z"),
            ),
        )
        val rows = buildChatRows(workspace(), snapshot, mapOf("a" to ChatLast("a", "Fixed the redirect uri.")))
        val groups = groupChatRows(rows)
        assertEquals(listOf("b"), groups.waiting.map { it.pane.key })
        assertEquals(listOf("c", "a"), groups.rest.map { it.pane.key })
        assertEquals("api", rows.first().project)
        assertEquals(listOf("a"), groupChatRows(rows, "redirect").rest.map { it.pane.key })
        assertTrue(groupChatRows(rows, "zzz").isEmpty)
    }

    @Test
    fun rowsWithoutTimeSinkAndKeepOrder() {
        val rows = buildChatRows(workspace(), null, mapOf("c" to ChatLast("c", "x", atMillis = 5_000)))
        val groups = groupChatRows(rows)
        assertEquals(listOf("c", "a"), groups.rest.map { it.pane.key })
    }

    @Test
    fun contextPercentComesFromTheMainAgent() {
        val snapshot = snapshotJson(
            agents = listOf(
                buildJsonObject { put("terminalId", "t-a"); put("role", "sub"); put("contextPct", 10) },
                buildJsonObject { put("terminalId", "t-a"); put("role", "main"); put("contextPct", 64.4) },
                buildJsonObject { put("terminalId", "t-z"); put("role", "main"); put("contextPct", 250) },
            ),
        )
        assertEquals(64, contextPctOf(snapshot, "t-a"))
        assertEquals(100, contextPctOf(snapshot, "t-z"))
        assertNull(contextPctOf(snapshot, "t-x"))
        assertNull(contextPctOf(snapshot, null))
    }

    @Test
    fun summaryFollowsWorkingWaitingLastText() {
        val ws = ChatWorkspace.parse(
            workspaceJson(
                listOf(
                    tabJson(
                        "t",
                        listOf(
                            paneJson("w", rail = "working"),
                            paneJson("q", rail = "asked", menuQuestion = "**Pick** a `plan`", waitText = "permission"),
                            paneJson("p", rail = "asked", waitText = "permission"),
                            paneJson("i", rail = "idle"),
                        ),
                    ),
                ),
            ),
        )
        val rows = buildChatRows(ws, null, mapOf("i" to ChatLast("i", "# Done\n\n- all green"))).associateBy { it.pane.key }
        val facts = ChatFacts(tool = "Bash", toolSummary = "npm test")
        assertEquals(RowSummary.Working("Bash", "npm test"), rowSummary(rows.getValue("w"), facts))
        assertEquals(RowSummary.Question("Pick a plan"), rowSummary(rows.getValue("q"), ChatFacts.None))
        assertEquals(RowSummary.Wait("permission"), rowSummary(rows.getValue("p"), ChatFacts.None))
        assertEquals(RowSummary.LastText("Done all green"), rowSummary(rows.getValue("i"), ChatFacts.None))
        assertEquals(RowSummary.Status, rowSummary(rows.getValue("i").copy(last = null), ChatFacts.None))
    }

    @Test
    fun searchAppearsOnlyForLongListsOrActiveQuery() {
        assertFalse(showInboxSearch(8, ""))
        assertTrue(showInboxSearch(9, ""))
        assertTrue(showInboxSearch(1, " x "))
        assertFalse(showInboxSearch(1, "  "))
    }

    @Test
    fun projectChoicesFavoritesFirstThenTabsAndRecentProject() {
        val snapshot = snapshotJson(
            favorites = listOf(
                buildJsonObject { put("dir", "/w/fav"); put("label", "Fav") },
                buildJsonObject { put("dir", "/w/api") },
            ),
        )
        val choices = projectChoices(snapshot, workspace().let { ws -> ws.copy(tabs = ws.tabs.map { it.copy(project = "/w/api") }) })
        assertEquals(listOf("Fav", "api"), choices.map { it.label })
        assertTrue(choices.all { it.favorite })
        val rows = buildChatRows(workspace(), null, emptyMap())
        assertEquals("C:\\work\\api", recentProject(rows, choices))
        assertEquals("/w/fav", recentProject(emptyList(), choices))
        assertNull(recentProject(emptyList(), emptyList()))
    }

    @Test
    fun aliasesOverridePaneTitleAndTabOrderFollowsTree() {
        val tree = buildJsonObject {
            put("dir", "row")
            put("a", buildJsonObject { put("pane", "b") })
            put("b", buildJsonObject { put("pane", "a") })
        }
        val tab = tabJson("t", listOf(paneJson("a", title = "A"), paneJson("b", title = "B"))).let { raw ->
            buildJsonObject { raw.forEach { (k, v) -> put(k, v) }; put("tree", tree) }
        }
        val ws = ChatWorkspace.parse(workspaceJson(listOf(tab)), mapOf("t-a" to "Renamed"))
        assertEquals(listOf("b", "a"), ws.tabs.single().panes.map { it.key })
        assertEquals("Renamed", ws.tabOfPane("a")!!.pane("a")!!.title)
    }

    @Test
    fun factsReadCurrentToolAndStatusSince() {
        val snapshot = snapshotJson(
            terminals = listOf(buildJsonObject { put("id", "t-a"); put("statusSince", "2026-11-20T09:00:00Z") }),
            agents = listOf(
                buildJsonObject {
                    put("terminalId", "t-a")
                    put("role", "main")
                    put("currentTool", "Edit")
                    put("currentToolSummary", "auth.ts")
                    put("currentToolStartedAt", "2026-11-20T09:05:00Z")
                },
            ),
        )
        val facts = ChatFacts.of(snapshot, "t-a")
        assertEquals("Edit", facts.tool)
        assertEquals("auth.ts", facts.toolSummary)
        assertEquals(isoMillis("2026-11-20T09:05:00Z"), facts.toolSinceMillis)
        assertEquals(isoMillis("2026-11-20T09:00:00Z"), facts.statusSinceMillis)
        assertEquals(ChatFacts.None, ChatFacts.of(null, "t-a"))
    }

    @Test
    fun toolCategoriesAndOrderedSummary() {
        assertEquals(ChatToolCat.Edit, catOfTool("apply_patch"))
        assertEquals(ChatToolCat.Other, catOfTool("mcp__orrery__open_session"))
        assertEquals(ChatToolCat.Other, catOfTool(null))
        assertEquals(
            listOf(ChatToolCat.Edit to 3, ChatToolCat.Run to 2),
            orderedSummary(mapOf(ChatToolCat.Run to 2, ChatToolCat.Edit to 3, ChatToolCat.Read to 0)),
        )
    }

    @Test
    fun elapsedUnits() {
        assertEquals(ElapsedUnit.LessThanMinute, shortElapsed(59_000).unit)
        assertEquals(Elapsed(ElapsedUnit.Minutes, 5), shortElapsed(5 * 60_000))
        assertEquals(Elapsed(ElapsedUnit.Hours, 2), shortElapsed(2 * 3_600_000L))
        assertEquals(Elapsed(ElapsedUnit.Days, 3), shortElapsed(3 * 86_400_000L))
        assertEquals(ElapsedUnit.LessThanMinute, shortElapsed(-5).unit)
        assertEquals(15_000L, msToNextMinute(45_000))
        assertEquals(60_000L, msToNextMinute(120_000))
    }

    @Test
    fun openTargetUsesChatOnlyForAgentsOnChatMachines() {
        val agent = ChatPane("a", "term", "A", PaneRail.Idle, agent = "claude", sessionId = "s")
        val shell = agent.copy(agent = null)
        assertTrue(openTarget(agent, true).chat)
        assertFalse(openTarget(agent, false).chat)
        assertFalse(openTarget(shell, true).chat)
        assertEquals("s", openTarget(agent, true).sessionId)
    }
}

package dev.ccm.orrery.remote.feature.workspace.domain

import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PaneActionsTest {
    private val model = WorkspaceModel.parse(workspace(listOf(tab("t1", listOf(pane("a"))), tab("t2", listOf(pane("b")))), closed = 2))
    private val agent = model.panes.first()

    @Test
    fun menuListsEveryActionForAgentPane() {
        val items = actionItems(agent, model, full = true)
        assertEquals(
            listOf(PaneAction.RenameTab, PaneAction.RenameSession, PaneAction.Move, PaneAction.Reopen, PaneAction.Compact, PaneAction.Close),
            items.map { it.action },
        )
        assertTrue(items.all { it.enabled })
    }

    @Test
    fun viewRoleDisablesEverything() {
        assertTrue(actionItems(agent, model, full = false).none { it.enabled })
    }

    @Test
    fun moveNeedsTwoTabsAndReopenNeedsClosed() {
        val solo = WorkspaceModel.parse(workspace(listOf(tab("t1", listOf(pane("a"))))))
        val items = actionItems(solo.panes.first(), solo, full = true).associate { it.action to it.enabled }
        assertFalse(items.getValue(PaneAction.Move))
        assertFalse(items.getValue(PaneAction.Reopen))
    }

    @Test
    fun shellPaneHasNoCompactOrSession() {
        val shell = PaneInfo.parse(pane("s", agent = null, terminalId = null))!!
        val actions = actionItems(shell, model, true).map { it.action }
        assertFalse(PaneAction.Compact in actions)
        assertFalse(PaneAction.RenameSession in actions)
    }

    @Test
    fun fieldsMatchProtocol() {
        assertEquals(JsonNull, renameTabFields("t", "").getValue("name"))
        assertEquals(JsonPrimitive("N"), renameTabFields("t", "N").getValue("name"))
        assertEquals(JsonNull, renameSessionFields("x", "").getValue("alias"))
        assertEquals(JsonPrimitive("t2"), moveFields("p", "t2").getValue("tabKey"))
        assertEquals(JsonPrimitive("p"), paneKeyFields("p").getValue("paneKey"))
    }

    @Test
    fun tapTargetsChatOnlyForAgentsWithChat() {
        assertEquals(PaneTarget.Chat, paneTarget(agent, chatEnabled = true))
        assertEquals(PaneTarget.Terminal, paneTarget(agent, chatEnabled = false))
        assertEquals(PaneTarget.Terminal, paneTarget(PaneInfo.parse(pane("s", agent = "shell"))!!, chatEnabled = true))
    }

    @Test
    fun openFormBuildsWsOpenFields() {
        assertNull(OpenPaneForm().fields())
        val form = OpenPaneForm(dir = "/w", preset = "claude", prompt = "  go  ", submit = true)
        val f = form.fields()!!
        assertEquals(JsonPrimitive("go"), f["prompt"])
        assertEquals(JsonPrimitive(true), f["submit"])
        val shell = form.copy(preset = "shell").fields()!!
        assertFalse("prompt" in shell || "submit" in shell)
        val noPrompt = form.copy(prompt = " ").fields()!!
        assertFalse("prompt" in noPrompt || "submit" in noPrompt)
    }

    @Test
    fun openNeedsDirOnlineFullAndNotBusy() {
        val form = OpenPaneForm(dir = "/w")
        assertTrue(form.canOpen(online = true, full = true))
        assertFalse(form.canOpen(online = false, full = true))
        assertFalse(form.canOpen(online = true, full = false))
        assertFalse(form.copy(busy = true).canOpen(true, true))
        assertFalse(OpenPaneForm().canOpen(true, true))
    }

    @Test
    fun elapsedUnits() {
        assertEquals(ElapsedUnit.LessThanMinute, shortElapsed(59_000).unit)
        assertEquals(Elapsed(ElapsedUnit.Minutes, 14), shortElapsed(14 * 60_000L))
        assertEquals(Elapsed(ElapsedUnit.Hours, 3), shortElapsed(3 * 3_600_000L + 5))
        assertEquals(Elapsed(ElapsedUnit.Days, 2), shortElapsed(2 * 86_400_000L))
        assertEquals(ElapsedUnit.LessThanMinute, shortElapsed(-5).unit)
    }
}

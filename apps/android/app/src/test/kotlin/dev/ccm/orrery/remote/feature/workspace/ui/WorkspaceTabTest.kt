package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceFeed
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class WorkspaceTabTest {
    @get:Rule
    val rule = createComposeRule()

    private val taps = Taps()

    private fun show(ui: WorkspaceUi, rows: List<dev.ccm.orrery.remote.feature.home.api.SwitchRow> = SWITCH_ROWS) {
        rule.setContent { OrreryTheme(darkTheme = false) { WorkspaceTab(ui, rows, { NOW }, taps.actions()) } }
    }

    @Test
    fun singleModeShowsNeedsYouPaneAndOpensIt() {
        show(readyUi())
        rule.onNodeWithTag("pane-card-b").assertIsDisplayed()
        rule.onNodeWithTag("pane-open-full").performClick()
        assertEquals(listOf("open:b"), taps.calls)
    }

    @Test
    fun gridModeListsPanesAndTapOpens() {
        show(readyUi(grid = true))
        rule.onNodeWithTag("grid-card-a").assertIsDisplayed()
        rule.onNodeWithTag("grid-card-b").performClick()
        assertEquals(listOf("open:b"), taps.calls)
    }

    @Test
    fun gridFilterNarrowsToNeedsYou() {
        show(readyUi(grid = true))
        rule.onNodeWithTag("filter-needs").performClick()
        rule.onNodeWithTag("grid-card-b").assertIsDisplayed()
        rule.onNodeWithTag("grid-card-a").assertDoesNotExist()
    }

    @Test
    fun tabStripSelectsTab() {
        show(readyUi())
        rule.onNodeWithTag("tab-t2").performClick()
        assertEquals(listOf("tab:t2"), taps.calls)
    }

    @Test
    fun headerButtonsReportTaps() {
        show(readyUi())
        rule.onNodeWithTag("workspace-view-mode").performClick()
        rule.onNodeWithTag("workspace-add").performClick()
        rule.onNodeWithTag("workspace-tab-add").performClick()
        assertEquals(listOf("grid", "add", "add"), taps.calls)
    }

    @Test
    fun viewRoleDisablesAddButton() {
        val hello = buildJsonObject { put("role", JsonPrimitive("view")) }
        show(readyUi(view = viewOf(hello = hello)))
        rule.onNodeWithTag("workspace-add").assertIsNotEnabled()
    }

    @Test
    fun reopenInMoreMenuCallsHandler() {
        show(readyUi())
        rule.onNodeWithTag("workspace-more").performClick()
        rule.onNodeWithTag("workspace-reopen").performClick()
        assertEquals(listOf("reopen"), taps.calls)
    }

    @Test
    fun longPressOpensActionsAndCloseNeedsConfirmation() {
        show(readyUi())
        rule.onNodeWithTag("pane-card-b").performTouchInput { longClick() }
        rule.onNodeWithTag("action-renametab").assertIsDisplayed()
        rule.onNodeWithTag("action-compact").assertIsDisplayed()
        rule.onNodeWithTag("action-close").performClick()
        assertTrue(taps.calls.isEmpty())
        rule.onNodeWithTag("orrery-dialog-confirm").performClick()
        assertEquals(listOf("close:b"), taps.calls)
    }

    @Test
    fun runningAgentHasStopActionThatChatRoleMayUse() {
        val hello = buildJsonObject { put("role", JsonPrimitive("chat")) }
        show(readyUi(grid = true, view = viewOf(hello = hello)))
        rule.onNodeWithTag("grid-card-a").performTouchInput { longClick() }
        rule.onNodeWithTag("action-close").assertIsNotEnabled()
        rule.onNodeWithTag("action-stop").performClick()
        assertEquals(listOf("stop:a"), taps.calls)
    }

    @Test
    fun askedPaneHasNoStopAction() {
        show(readyUi())
        rule.onNodeWithTag("pane-card-b").performTouchInput { longClick() }
        rule.onNodeWithTag("action-stop").assertDoesNotExist()
    }

    @Test
    fun moveListsOtherTabsAndPicks() {
        show(readyUi())
        rule.onNodeWithTag("pane-card-b").performTouchInput { longClick() }
        rule.onNodeWithTag("action-move").performClick()
        rule.onNodeWithTag("move-t2").performClick()
        assertEquals(listOf("move:b:t2"), taps.calls)
    }

    @Test
    fun compactNeedsConfirmationAndCancelDoesNothing() {
        show(readyUi())
        rule.onNodeWithTag("pane-card-b").performTouchInput { longClick() }
        rule.onNodeWithTag("action-compact").performClick()
        rule.onNodeWithTag("orrery-dialog-cancel").performClick()
        assertTrue(taps.calls.isEmpty())
    }

    @Test
    fun viewRoleActionsAreDisabled() {
        val hello = buildJsonObject { put("role", JsonPrimitive("view")) }
        show(readyUi(view = viewOf(hello = hello)))
        rule.onNodeWithTag("pane-card-b").performTouchInput { longClick() }
        rule.onNodeWithTag("action-close").assertIsNotEnabled()
        rule.onNodeWithTag("action-renametab").assertIsNotEnabled()
    }

    @Test
    fun offlineShowsBannerWithCachedDataAndRetryNow() {
        show(offlineUi())
        rule.onNodeWithTag("offline-notice").assertIsDisplayed()
        rule.onNodeWithTag("pane-card-b").assertIsDisplayed()
    }

    @Test
    fun loadingShowsSkeletonWithoutCards() {
        show(uiOf(WorkspaceFeed("Mac", dev.ccm.orrery.remote.remote.link.LinkState(), viewOf(workspace = null, updatedAt = null))))
        rule.onNodeWithTag("workspace-skeleton").assertIsDisplayed()
    }

    @Test
    fun timeoutShowsRetryInPlace() {
        show(uiOf(WorkspaceFeed("Mac", dev.ccm.orrery.remote.remote.link.LinkState(), viewOf(workspace = null, updatedAt = null)), timedOut = true))
        rule.onNodeWithTag("workspace-skeleton").assertDoesNotExist()
        rule.onNodeWithText("Retry").performClick()
        assertEquals(listOf("retry"), taps.calls)
    }

    @Test
    fun machineChipOpensSwitchSheet() {
        show(readyUi())
        rule.onNodeWithTag("machine-switch-chip").performClick()
        rule.onNodeWithTag("machine-switch-n").performClick()
        assertEquals(listOf("switch:n"), taps.calls)
    }


    @Test(timeout = 60_000)
    fun renameTabSubmitsTheTypedName() {
        show(readyUi())
        rule.onNodeWithTag("pane-card-b").performTouchInput { longClick() }
        rule.onNodeWithTag("action-renametab").performClick()
        rule.onNodeWithTag("rename-field").performTextReplacement("Backend")
        rule.onNodeWithTag("rename-save").performClick()
        assertEquals(1, taps.calls.size)
        assertTrue(taps.calls.single().startsWith("renameTab:") && taps.calls.single().endsWith(":Backend"))
    }

    @Test(timeout = 60_000)
    fun renameSessionSubmitsTheTypedAlias() {
        show(readyUi())
        rule.onNodeWithTag("pane-card-b").performTouchInput { longClick() }
        rule.onNodeWithTag("action-renamesession").performClick()
        rule.onNodeWithTag("rename-field").performTextReplacement(" Fixer ")
        rule.onNodeWithTag("rename-save").performClick()
        assertEquals(1, taps.calls.size)
        assertTrue(taps.calls.single().startsWith("renameSession:"))
        assertTrue(taps.calls.single().endsWith(":Fixer"))
    }

    @Test
    fun moreMenuOpensMissionControl() {
        show(readyUi())
        rule.onNodeWithTag("workspace-more").performClick()
        rule.onNodeWithTag("workspace-mission").performClick()
        assertEquals(listOf("mission"), taps.calls)
    }
}

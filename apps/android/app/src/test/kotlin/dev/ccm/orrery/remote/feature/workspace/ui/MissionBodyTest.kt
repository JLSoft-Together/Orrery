package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceFeed
import dev.ccm.orrery.remote.remote.link.LinkState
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
class MissionBodyTest {
    @get:Rule
    val rule = createComposeRule()

    private val taps = Taps()
    private var retries = 0

    private fun show(ui: WorkspaceUi, tabKey: String? = null) {
        val actions = MissionActions({ retries++ }, { taps.calls += "open:${it.key}" }, taps.handlers())
        rule.setContent { OrreryTheme(darkTheme = false) { MissionBody(ui, actions, tabKey = tabKey) } }
    }

    @Test
    fun listsPanesOfEveryTabWithTabCaptionAndOpens() {
        show(readyUi())
        rule.onNodeWithTag("grid-card-a").assertIsDisplayed()
        rule.onNodeWithTag("grid-card-b").assertIsDisplayed()
        rule.onNodeWithTag("grid-card-c").assertIsDisplayed()
        rule.onNodeWithTag("grid-card-c").performClick()
        assertEquals(listOf("open:c"), taps.calls)
    }

    @Test
    fun filterNarrowsAcrossTabs() {
        show(readyUi())
        rule.onNodeWithTag("filter-done").performClick()
        rule.onNodeWithTag("grid-card-c").assertIsDisplayed()
        rule.onNodeWithTag("grid-card-a").assertDoesNotExist()
        rule.onNodeWithTag("filter-needs").performClick()
        rule.onNodeWithTag("grid-card-b").assertIsDisplayed()
        rule.onNodeWithTag("grid-card-c").assertDoesNotExist()
    }

    @Test
    fun tabKeyScopesToOneTab() {
        show(readyUi(), tabKey = "t2")
        rule.onNodeWithTag("grid-card-c").assertIsDisplayed()
        rule.onNodeWithTag("grid-card-a").assertDoesNotExist()
    }

    @Test
    fun emptyFilterShowsMissionEmpty() {
        show(readyUi(), tabKey = "t2")
        rule.onNodeWithTag("filter-needs").performClick()
        rule.onNodeWithText("No pane matches this filter").assertIsDisplayed()
    }

    @Test
    fun longPressOpensPaneActions() {
        show(readyUi())
        rule.onNodeWithTag("grid-card-b").performTouchInput { longClick() }
        rule.onNodeWithTag("action-compact").assertIsDisplayed()
        rule.onNodeWithTag("action-close").performClick()
        rule.onNodeWithTag("orrery-dialog-confirm").performClick()
        assertTrue(taps.calls == listOf("close:b"))
    }

    @Test
    fun loadingShowsSkeleton() {
        show(uiOf(WorkspaceFeed("Mac", LinkState(), viewOf(workspace = null, updatedAt = null))))
        rule.onNodeWithTag("workspace-skeleton").assertIsDisplayed()
    }

    @Test
    fun timeoutShowsErrorAndRetry() {
        show(uiOf(WorkspaceFeed("Mac", LinkState(), viewOf(workspace = null, updatedAt = null)), timedOut = true))
        rule.onNodeWithText("Retry").performClick()
        assertEquals(1, retries)
    }
}

package dev.ccm.orrery.remote.feature.home.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.performTouchInput
import dev.ccm.orrery.remote.core.theme.OrreryTheme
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
class HomeScreenTest {
    @get:Rule
    val rule = createComposeRule()

    private val taps = Taps()

    private fun show(state: HomeUiState, debug: Boolean = false) {
        rule.setContent { OrreryTheme(darkTheme = false) { HomeScreen(state, taps.actions(debug), nowMillis = { NOW }) } }
    }

    @Test
    fun tappingACardReportsItsId() {
        show(twoMachinesState())
        rule.onNodeWithTag("machine-card-a").performClick()
        assertEquals(listOf("open:a"), taps.calls)
    }

    @Test
    fun emptyStateOffersPairing() {
        show(emptyState())
        rule.onNodeWithTag("pair-empty").performClick()
        assertEquals(listOf("pair"), taps.calls)
    }

    @Test
    fun loadingShowsNoContent() {
        show(HomeUiState.Loading)
        rule.onNodeWithTag("home-list").assertDoesNotExist()
    }

    @Test
    fun menuListsRenameReconnectAndForgetForUnreadyMachines() {
        show(twoMachinesState())
        rule.onNodeWithTag("machine-menu-b").performClick()
        rule.onNodeWithTag("machine-rename").assertIsDisplayed()
        rule.onNodeWithTag("machine-reconnect").assertIsDisplayed()
        rule.onNodeWithTag("machine-forget").assertIsDisplayed()
    }

    @Test(timeout = 60_000)
    fun menuRenameSubmitsTheTypedName() {
        show(twoMachinesState())
        rule.onNodeWithTag("machine-menu-a").performClick()
        rule.onNodeWithTag("machine-rename").performClick()
        rule.onNodeWithTag("rename-field").performTextReplacement("  Studio  ")
        rule.onNodeWithTag("rename-save").performClick()
        assertEquals(listOf("rename:a:Studio"), taps.calls)
        rule.onNodeWithTag("rename-field").assertDoesNotExist()
    }

    @Test(timeout = 60_000)
    fun longPressOpensRenameAndCancelKeepsName() {
        show(twoMachinesState())
        rule.onNodeWithTag("machine-card-a").performTouchInput { longClick() }
        rule.onNodeWithTag("rename-field").assertIsDisplayed()
        rule.onNodeWithTag("rename-cancel").performClick()
        assertTrue(taps.calls.isEmpty())
        rule.onNodeWithTag("rename-field").assertDoesNotExist()
    }

    @Test
    fun menuForgetNeedsConfirmation() {
        show(twoMachinesState())
        rule.onNodeWithTag("machine-menu-b").performClick()
        rule.onNodeWithTag("machine-forget").performClick()
        assertTrue(taps.calls.isEmpty())
        rule.onNodeWithTag("orrery-dialog-cancel").performClick()
        assertTrue(taps.calls.isEmpty())
        rule.onNodeWithTag("machine-menu-b").performClick()
        rule.onNodeWithTag("machine-forget").performClick()
        rule.onNodeWithTag("orrery-dialog-confirm").performClick()
        assertEquals(listOf("forget:b"), taps.calls)
    }

    @Test
    fun menuReconnectOnlyForUnreadyMachines() {
        show(twoMachinesState())
        rule.onNodeWithTag("machine-menu-a").performClick()
        rule.onNodeWithTag("machine-reconnect").assertDoesNotExist()
        rule.onNodeWithTag("machine-rename").assertIsDisplayed()
    }

    @Test
    fun reconnectingCardShowsCountdownAndHeldRetry() {
        show(twoMachinesState())
        rule.onNodeWithText("Reconnecting in 9s, attempt 3").assertIsDisplayed()
        rule.onNodeWithText("Retry now").performClick()
        assertEquals(listOf("retry:b"), taps.calls)
    }

    @Test
    fun offlineRetryHitsOnlyLiveUnrevokedMachinesWithCooldown() {
        show(offlineState())
        rule.onNodeWithTag("home-offline").assertIsDisplayed()
        rule.onNodeWithText("No computer connected").assertIsDisplayed()
        rule.onNodeWithText("Connected").assertDoesNotExist()
        rule.onNodeWithTag("home-offline-retry").performClick()
        assertEquals(listOf("retry:a"), taps.calls)
        rule.onNodeWithTag("home-offline-retry").performClick()
        assertEquals(listOf("retry:a"), taps.calls)
        rule.mainClock.advanceTimeBy(RETRY_COOLDOWN_MILLIS + 100)
        rule.onNodeWithTag("home-offline-retry").performClick()
        assertEquals(listOf("retry:a", "retry:a"), taps.calls)
    }

    @Test
    fun connectingDisablesRetry() {
        show(connectingState())
        rule.onNodeWithText("Connecting to your computers").assertIsDisplayed()
        rule.onNodeWithTag("home-offline-retry").assertIsNotEnabled()
    }

    @Test
    fun connectedHidesOfflineNotice() {
        show(twoMachinesState())
        rule.onNodeWithTag("home-offline").assertDoesNotExist()
        rule.onNodeWithText("CONNECTED, 3").assertIsDisplayed()
    }

    @Test
    fun allWaitingStripOpensTheInbox() {
        show(twoMachinesState())
        rule.onNodeWithText("3 waiting on you").performClick()
        assertEquals(listOf("inbox"), taps.calls)
    }

    @Test
    fun cleanOldConfirmsThenReportsTheIds() {
        show(twoMachinesState())
        rule.onNodeWithTag("home-list").performScrollToNode(hasTestTag("clean-old"))
        rule.onNodeWithTag("clean-old").performClick()
        rule.onNodeWithTag("orrery-dialog-confirm").performClick()
        assertEquals(listOf("clean:d"), taps.calls)
    }

    @Test
    fun pairButtonAndStatesTile() {
        show(twoMachinesState())
        rule.onNodeWithTag("pair-fab").performClick()
        rule.onNodeWithTag("home-list").performScrollToNode(hasTestTag("home-states"))
        rule.onNodeWithTag("home-states").performClick()
        assertEquals(listOf("pair", "states"), taps.calls)
    }

    @Test
    fun debugMenuOnlyWhenProvided() {
        show(twoMachinesState(), debug = true)
        rule.onNodeWithTag("debug-menu").performClick()
        rule.onNodeWithTag("debug-terminal-spike").performClick()
        assertEquals(listOf("spike"), taps.calls)
    }

    @Test
    fun noDebugMenuInRelease() {
        show(twoMachinesState())
        rule.onNodeWithTag("debug-menu").assertDoesNotExist()
    }
}

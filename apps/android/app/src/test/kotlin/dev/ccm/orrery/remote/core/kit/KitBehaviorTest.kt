package dev.ccm.orrery.remote.core.kit

import androidx.compose.runtime.getValue
import androidx.compose.material3.Text
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class KitBehaviorTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun errorStateRetryInvokesCallback() {
        var retries = 0
        rule.setContent { OrreryTheme(darkTheme = false) { ErrorState(onRetry = { retries++ }) } }
        rule.onNodeWithText("Retry").performClick()
        assertEquals(1, retries)
    }

    @Test
    fun segmentedSelectionFollowsTap() {
        rule.setContent {
            var index by mutableIntStateOf(0)
            OrreryTheme(darkTheme = true) {
                OrrerySegmented(labels = listOf("A", "B", "C"), index = index, onChange = { index = it })
            }
        }
        rule.onNodeWithTag("seg-0").assertIsSelected()
        rule.onNodeWithTag("seg-2").performClick()
        rule.onNodeWithTag("seg-2").assertIsSelected()
    }

    @Test
    fun bannerShowsReasonCountdownAndRetry() {
        var retried = false
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                ConnectionBanner(link = ReconnectingLink, nowMillis = 4_000, onRetryNow = { retried = true })
            }
        }
        rule.onNodeWithText("Reconnecting in 9s, attempt 3").assertExists()
        rule.onNodeWithText("The computer cannot be reached away from home", substring = true).assertExists()
        rule.onNodeWithText("Retry now").performClick()
        assertTrue(retried)
    }

    @Test
    fun bannerHiddenWhenReady() {
        rule.setContent { OrreryTheme(darkTheme = false) { ConnectionBanner(link = ReadyLink, nowMillis = 0, onRetryNow = {}) } }
        rule.onNodeWithText("Retry now").assertDoesNotExist()
    }

    @Test
    fun countdownRoundsUpAndClamps() {
        assertEquals(12, retryCountdownSeconds(ReconnectingLink, 1_000))
        assertEquals(9, retryCountdownSeconds(ReconnectingLink, 4_000))
        assertEquals(1, retryCountdownSeconds(ReconnectingLink, 12_500))
        assertEquals(0, retryCountdownSeconds(ReconnectingLink, 99_000))
        assertNull(retryCountdownSeconds(LinkState(status = LinkStatus.Offline), 0))
    }

    @Test
    fun bannerVisibilityRules() {
        assertFalse(ReadyLink.showsBanner())
        assertFalse(LinkState(status = LinkStatus.Revoked).showsBanner())
        assertTrue(LinkState(status = LinkStatus.Offline).showsBanner())
    }

    @Test
    fun longTextThreshold() {
        assertFalse(isLongText("a".repeat(140)))
        assertTrue(isLongText("a".repeat(141)))
    }

    @Test
    fun searchFieldClearEmptiesValue() {
        var value = "abc"
        rule.setContent {
            var text by mutableStateOf(value)
            OrreryTheme(darkTheme = false) {
                OrrerySearchField(value = text, onValueChange = { text = it; value = it }, placeholder = "Search", clearDescription = "Clear")
            }
        }
        rule.onNodeWithContentDescription("Clear").performClick()
        assertEquals("", value)
    }

    @Test
    fun stateHostErrorRetries() {
        var retries = 0
        rule.setContent {
            OrreryTheme(darkTheme = true) {
                StateHost<String>(state = UiState.Error("boom"), onRetry = { retries++ }) { }
            }
        }
        rule.onNodeWithText("boom").assertExists()
        rule.onNodeWithText("Retry").performClick()
        assertEquals(1, retries)
    }

    @Test
    fun stateHostShowsContent() {
        rule.setContent { OrreryTheme(darkTheme = true) { StateHost(state = UiState.Content("hello"), onRetry = {}) { Text(it) } } }
        rule.onNodeWithText("hello").assertExists()
    }

    @Test
    fun listRowClickAndSelected() {
        var clicks = 0
        rule.setContent { OrreryTheme(darkTheme = false) { ListRow(title = "Row", selected = true, onClick = { clicks++ }) } }
        rule.onNodeWithText("Row").assertIsSelected().performClick()
        assertEquals(1, clicks)
    }

    @Test
    fun countdownSecondsRoundsUp() {
        assertEquals(3, countdownSeconds(3_000, 0))
        assertEquals(1, countdownSeconds(3_000, 2_001))
        assertEquals(0, countdownSeconds(3_000, 3_000))
    }
}

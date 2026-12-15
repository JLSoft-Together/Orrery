package dev.ccm.orrery.remote.core.kit

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h640dp-xxhdpi")
class CalmBannerTest {
    @get:Rule
    val rule = createComposeRule()

    private var link by mutableStateOf(ReadyLink)
    private var retries = 0

    private fun show() {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                CalmConnectionBanner("m", link, { rule.mainClock.currentTime }, { retries++ })
            }
        }
        rule.mainClock.advanceTimeBy(50)
    }

    private fun advance(ms: Long) {
        var left = ms
        while (left > 0) {
            val step = minOf(left, 250L)
            rule.mainClock.advanceTimeBy(step)
            left -= step
        }
    }

    private fun change(next: LinkState) {
        link = next
        androidx.compose.runtime.snapshots.Snapshot.sendApplyNotifications()
        rule.mainClock.advanceTimeByFrame()
        rule.mainClock.advanceTimeByFrame()
    }

    private val dropped = LinkState(status = LinkStatus.Reconnecting, reason = LinkReason.NetworkLost, attempt = 1, retryInMillis = 8_000, retrySetAtMillis = 0)

    @Test
    fun aDropShorterThanThreeSecondsNeverFlashesTheBanner() {
        show()
        change(dropped)
        advance(1_000)
        rule.onNodeWithText("Retry now").assertDoesNotExist()
        advance(1_500)
        rule.onNodeWithText("Retry now").assertDoesNotExist()
        change(ReadyLink)
        advance(5_000)
        rule.onNodeWithText("Retry now").assertDoesNotExist()
    }

    @Test
    fun aLongerDropShowsTheBannerOnlyAfterTheGraceAndRetryResets() {
        show()
        change(dropped)
        advance(2_000)
        rule.onNodeWithText("Retry now").assertDoesNotExist()
        advance(2_500)
        rule.onNodeWithText("Retry now").assertExists()
        rule.onNodeWithText("Retry now").performClick()
        assertEquals(1, retries)
    }

    @Test
    fun offlineAtOnceStillShowsWithoutWaiting() {
        show()
        change(LinkState(status = LinkStatus.Offline, reason = LinkReason.NetworkLost))
        advance(100)
        rule.onNodeWithText("Retry now").assertExists()
    }

    @Test
    fun theBannerGoesAwayWhenTheLinkIsBack() {
        show()
        change(dropped)
        advance(4_500)
        rule.onNodeWithText("Retry now").assertExists()
        change(ReadyLink)
        advance(1_500)
        rule.onNodeWithText("Retry now").assertDoesNotExist()
    }
}

package dev.ccm.orrery.remote.feature.pairing.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.pairing.domain.NoNotifyAsk
import dev.ccm.orrery.remote.feature.pairing.domain.NotifyAsk
import dev.ccm.orrery.remote.feature.pairing.domain.PairRequest
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.pairing.PairFailure
import kotlinx.coroutines.CompletableDeferred
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class PairScreenTest {
    @get:Rule
    val rule = createComposeRule()

    private val noScanner: QrScannerSlot = { modifier, _ -> Box(modifier) }

    private fun show(
        vm: PairViewModel,
        onPaired: (String) -> Unit = {},
        onClose: () -> Unit = {},
        notifyAsk: NotifyAsk = NoNotifyAsk,
        paste: Boolean = false,
    ) {
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                PairScreen(vm, onClose = onClose, onPaired = onPaired, scanner = noScanner, startInPaste = paste, notifyAsk = notifyAsk)
            }
        }
    }

    private class AskOnce(var need: Boolean) : NotifyAsk {
        var marks = 0

        override suspend fun needed() = need

        override fun markAsked() {
            marks++
            need = false
        }
    }

    @Test
    fun scanPageGivesTheDesktopHintAndAPasteLinkInRelease() {
        show(PairViewModel(FakeGateway(), null))
        rule.onNodeWithText("On the computer, click Pair phone").assertExists()
        rule.onNodeWithText("Can't scan? Paste pairing link").performClick()
        rule.onNodeWithTag("pair-paste-field").assertExists()
        rule.onNodeWithTag("pair-paste-scan").performClick()
        rule.onNodeWithTag("pair-scanner").assertExists()
    }

    @Test
    fun badPastedTextShowsAnErrorAndNeverPairs() {
        val gateway = FakeGateway()
        show(PairViewModel(gateway, null), paste = true)
        rule.onNodeWithTag("pair-paste-field").performTextInput("hello world")
        rule.onNodeWithTag("pair-paste-submit").performClick()
        rule.onNodeWithText("This is not a pairing link. Copy it again on the computer.").assertExists()
        assertEquals(emptyList<String>(), gateway.codes)
    }

    @Test
    fun differentNetworkSaysTheComputerHasNotTurnedOnAwayFromHome() {
        val gateway = FakeGateway().apply { failure = PairFailure.NoRoute }
        show(PairViewModel(gateway, null), paste = true)
        rule.onNodeWithTag("pair-paste-field").performTextInput("orrery-remote://pair?q=qr")
        rule.onNodeWithTag("pair-paste-submit").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("The computer has not turned on use away from home", substring = true).assertExists()
    }

    @Test
    fun afterPairingNotificationsAreAskedOnceThenTheAppGoesOn() {
        val ask = AskOnce(need = true)
        var paired: String? = null
        show(PairViewModel(FakeGateway(), null), onPaired = { paired = it }, notifyAsk = ask, paste = true)
        rule.onNodeWithTag("pair-paste-field").performTextInput("qr")
        rule.onNodeWithTag("pair-paste-submit").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("pair-notify").assertExists()
        assertEquals(null, paired)
        rule.onNodeWithTag("pair-notify-later").performClick()
        rule.waitForIdle()
        assertEquals("machine-x", paired)
        assertEquals(1, ask.marks)
    }

    @Test
    fun pageShowsTheRouteInUseLanThenRelayThenFailureWithRetry() {
        val gateway = FakeGateway().apply { hold = CompletableDeferred() }
        val vm = PairViewModel(gateway, null)
        show(vm, paste = true)
        rule.onNodeWithTag("pair-paste-field").performTextInput("qr")
        rule.onNodeWithTag("pair-paste-submit").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("pair-route-lan").assertExists()
        rule.onNodeWithText("Pairing over the same Wi-Fi...").assertExists()
        rule.runOnIdle { gateway.listener!!(LinkRoute.Relay) }
        rule.onNodeWithTag("pair-route-relay").assertExists()
        gateway.failure = PairFailure.Network
        rule.runOnIdle { gateway.hold!!.complete(Unit) }
        rule.waitForIdle()
        rule.onNodeWithTag("pair-route-relay").assertDoesNotExist()
        rule.onNodeWithTag("pair-error").assertExists()
        rule.onNodeWithText("Connection lost while pairing. Scan again.").assertExists()
        gateway.failure = null
        rule.onNodeWithTag("pair-retry").performClick()
        rule.waitForIdle()
        assertEquals(listOf("qr", "qr"), gateway.codes)
    }

    @Test
    fun confirmSheetShowsTheMachineNameAndPairsOnConfirm() {
        val gateway = FakeGateway()
        val vm = PairViewModel(gateway, PairRequest(LAN_QR, fromShell = true))
        var paired: String? = null
        show(vm, onPaired = { paired = it })
        rule.onNodeWithTag("pair-confirm").assertExists()
        rule.onNodeWithText("Pair with Studio PC?").assertExists()
        rule.onNodeWithText("Via USB cable").assertExists()
        rule.onNodeWithText("Address 192.168.1.20").assertExists()
        rule.onNodeWithTag("pair-confirm-pair").performClick()
        rule.waitForIdle()
        assertEquals("machine-x", paired)
        assertEquals(listOf(LAN_QR), gateway.codes)
    }

    @Test
    fun blockedWebLinkHidesPairAndCancelCloses() {
        val gateway = FakeGateway(phone = listOf("10.9.9.9"))
        val vm = PairViewModel(gateway, PairRequest(LAN_QR, fromShell = false, fromLink = true))
        var closed = false
        show(vm, onClose = { closed = true })
        rule.onNodeWithText("This code is not on the current Wi-Fi network").assertExists()
        rule.onNodeWithTag("pair-confirm-pair").assertDoesNotExist()
        rule.onNodeWithTag("pair-confirm-cancel").performClick()
        rule.waitForIdle()
        assertEquals(true, closed)
    }
}

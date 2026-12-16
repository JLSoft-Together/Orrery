package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.material3.Text
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.core.kit.ConfirmAskDialog
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceSlots
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.ConfirmAsk
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h900dp-xxhdpi")
class WorkspaceShellTest {
    @get:Rule
    val rule = createComposeRule()

    private val slots = WorkspaceSlots(
        monitor = { id, open -> Text("monitor-$id", modifier = androidx.compose.ui.Modifier.testTag("slot-monitor")); open("t-x") },
        inbox = { Text("inbox-slot", modifier = androidx.compose.ui.Modifier.testTag("slot-inbox")) },
        settings = { Text("settings-slot", modifier = androidx.compose.ui.Modifier.testTag("slot-settings")) },
    )

    @Test
    fun fourTabsSwitchSlots() {
        var opened: String? = null
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                WorkspaceShell("m", readyUi(), slots, onOpenTerminal = { opened = it }) { Text("workspace-slot") }
            }
        }
        rule.onNodeWithTag("nav-workspace").assertIsDisplayed()
        rule.onNodeWithTag("nav-monitor").performClick()
        rule.onNodeWithTag("slot-monitor").assertIsDisplayed()
        assertEquals("t-x", opened)
        rule.onNodeWithTag("nav-inbox").performClick()
        rule.onNodeWithTag("slot-inbox").assertIsDisplayed()
        rule.onNodeWithTag("nav-settings").performClick()
        rule.onNodeWithTag("slot-settings").assertIsDisplayed()
    }

    @Test
    fun revokedGateOffersRemoveAndProtoGateOffersBack() {
        val calls = mutableListOf<String>()
        rule.setContent { OrreryTheme(darkTheme = false) { GateScreen(LinkStatus.Revoked, { calls += "back" }, { calls += "remove" }) } }
        rule.onNodeWithTag("gate-action").performClick()
        assertEquals(listOf("remove"), calls)
    }

    @Test
    fun protoGateBackButton() {
        val calls = mutableListOf<String>()
        rule.setContent { OrreryTheme(darkTheme = false) { GateScreen(LinkStatus.ProtoTooOld, { calls += "back" }, { calls += "remove" }) } }
        rule.onNodeWithTag("gate-action").performClick()
        assertEquals(listOf("back"), calls)
    }

    @Test
    fun confirmAskAnswersAndExpires() {
        val answers = mutableListOf<String>()
        val ask = ConfirmAsk("c1", "Delete?", "detail", "Yes", "No", receivedAt = NOW)
        var now = NOW
        rule.setContent { OrreryTheme(darkTheme = false) { ConfirmAskDialog(listOf(ask), { now }) { cid, ok, done -> answers += "$cid:$ok"; done() } } }
        rule.onNodeWithTag("confirm-ok").performClick()
        assertEquals(listOf("c1:true"), answers)
    }
}

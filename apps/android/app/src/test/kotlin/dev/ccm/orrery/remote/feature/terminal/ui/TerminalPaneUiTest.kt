package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pinch
import androidx.compose.ui.test.doubleClick
import androidx.compose.ui.test.onNodeWithContentDescription
import dev.ccm.orrery.remote.feature.terminal.domain.PaneContext
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneFacts
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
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
@Config(sdk = [35], qualifiers = "w360dp-h740dp-xxhdpi")
class TerminalPaneUiTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun lineInputPastesPressesEnterAndClears() {
        val h = TerminalHarness().also { it.show(rule) }
        rule.onNodeWithTag("input").performTextInput("xin chào")
        rule.onNodeWithTag("send").performClick()
        rule.waitForIdle()
        assertEquals("xin chào\r", h.session.sent)
        assertTrue(h.session.inputs.all { it.second })
        rule.onNodeWithText("xin chào").assertDoesNotExist()
    }

    @Test
    fun focusingInputMarksTyping() {
        val h = TerminalHarness().also { it.show(rule) }
        rule.onNodeWithText("View only").assertExists()
        rule.onNodeWithTag("input").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("You are typing").assertExists()
        assertTrue(h.vm.state.value.typing)
    }

    @Test
    fun extraKeysSendAndScrolledKeysStillWork() {
        val h = TerminalHarness().also { it.show(rule) }
        rule.onNodeWithTag("key-esc").performClick()
        rule.onNodeWithTag("key-enter").performClick()
        rule.onNodeWithTag("key-ctrl-c").performScrollTo().performClick()
        rule.waitForIdle()
        assertEquals(listOf("\u001b", "\r", "\u0003"), h.session.inputs.map { it.first })
    }

    @Test
    fun stickyCtrlArmsThenAppliesToTypedLetter() {
        val h = TerminalHarness().also { it.show(rule) }
        rule.onNodeWithTag("key-ctrl").performScrollTo().performClick()
        rule.waitForIdle()
        rule.onNodeWithContentDescription("ctrl").assertExists()
        h.vm.sendText("d")
        rule.waitForIdle()
        assertEquals("\u0004", h.session.sent)
    }

    @Test
    fun permissionBarCallsActionsOnlyOnTap() {
        val p = pane(rail = "asked", waitText = "Bash: ls")
        val h = TerminalHarness(PaneContext(p, TerminalPaneFacts(statusSinceMillis = 99L), READY)).also { it.show(rule) }
        rule.onNodeWithText("Bash: ls").assertExists()
        rule.waitForIdle()
        assertTrue(h.actions.keys.isEmpty())
        for (k in listOf("approve", "2", "deny", "esc")) rule.onNodeWithTag("answer-$k").performClick()
        rule.waitForIdle()
        assertEquals(listOf("approve", "2", "deny", "esc"), h.actions.keys.map { it.second })
        assertTrue(h.actions.keys.all { it.first == "a" && it.third == 99L })
        assertTrue(h.session.inputs.isEmpty())
    }

    @Test
    fun permissionBarHiddenUnlessAskedAndOffWhenOffline() {
        TerminalHarness(ctx(pane(rail = "asked"), link = LinkState())).also { it.show(rule) }
        rule.onNodeWithTag("answer-approve").assertIsNotEnabled()
    }

    @Test
    fun permissionBarAbsentForIdlePane() {
        TerminalHarness().also { it.show(rule) }
        rule.onNodeWithTag("answer-approve").assertDoesNotExist()
    }

    @Test
    fun readModeOpensPlainTextAndGoesBack() {
        val h = TerminalHarness().also { it.show(rule) }
        h.session.tailBytes = "\u001b[31mhello\u001b[0m world\r\nboom error here\r\n".toByteArray()
        rule.onNodeWithTag("read-open").performClick()
        rule.waitForIdle()
        rule.onNodeWithText("hello world").assertExists()
        rule.onNodeWithContentDescription("Back to terminal").performClick()
        rule.waitForIdle()
        assertNull(h.vm.state.value.read)
        assertTrue(h.session.inputs.isEmpty())
        assertTrue(h.actions.keys.isEmpty())
    }

    @Test
    fun readSearchCountsAndSteps() {
        val h = TerminalHarness().also { it.show(rule) }
        h.session.tailBytes = "alpha\nbeta\nalpha two\ngamma".toByteArray()
        rule.onNodeWithTag("read-open").performClick()
        rule.onNodeWithTag("read-search").performTextInput("alpha")
        rule.waitForIdle()
        rule.onNodeWithText("1 of 2").assertExists()
        rule.onNodeWithTag("read-next").performClick()
        rule.onNodeWithText("2 of 2").assertExists()
        rule.onNodeWithTag("read-next").performClick()
        rule.onNodeWithText("1 of 2").assertExists()
        rule.onNodeWithTag("read-copy").assertIsEnabled()
        rule.onNodeWithTag("read-error").assertIsNotEnabled()
    }

    @Test
    fun emptyReadShowsNoteAndCopyIsOff() {
        TerminalHarness().also { it.show(rule) }
        rule.onNodeWithTag("read-open").performClick()
        rule.onNodeWithTag("read-empty").assertExists()
        rule.onNodeWithTag("read-copy").assertIsNotEnabled()
    }

    @Test
    fun attachLimitIsExplained() {
        TerminalHarness(sessionError = "limit").also { it.show(rule) }
        rule.onNodeWithText("Only 4 terminals can be watched at once. Close one first.").assertExists()
    }

    @Test
    fun exitShowsEndAndStopsTyping() {
        val h = TerminalHarness().also { it.show(rule) }
        h.session.event { it.copy(exited = true, exitCode = 2) }
        rule.waitForIdle()
        rule.onNodeWithText("Session ended (code 2)").assertExists()
        rule.onNodeWithTag("direct-toggle").assertIsNotEnabled()
        h.session.event { it.copy(exitCode = null) }
        rule.onNodeWithText("Lost the terminal on the computer").assertExists()
    }

    @Test
    fun nonTerminalPaneSaysSo() {
        val h = TerminalHarness(ctx(pane(kind = "file"))).also { it.show(rule) }
        rule.onNodeWithText("This pane is not a terminal. Open it on the computer.").assertExists()
        assertTrue(h.sessions.opened.isEmpty())
    }

    @Test
    fun queuedStripSendAndDrop() {
        val h = TerminalHarness().also { it.show(rule) }
        h.session.event { it.copy(queued = 7) }
        rule.onNodeWithText("7 characters not sent").assertExists()
        assertEquals(0, h.session.queuedSends)
        rule.onNodeWithTag("term-unsent-send").performClick()
        rule.onNodeWithTag("term-unsent-drop").performClick()
        rule.waitForIdle()
        assertEquals(1, h.session.queuedSends)
        assertEquals(1, h.session.drops)
        h.session.event { it.copy(queued = 0) }
        rule.onNodeWithTag("term-unsent").assertDoesNotExist()
    }

    @Test
    fun viewOnlyPhoneSaysSoAndKeysAreOff() {
        TerminalHarness(ctx().copy(role = DeviceRole.View)).also { it.show(rule) }
        rule.onAllNodesWithText("This phone is view only").assertCountEquals(2)
        rule.onNodeWithTag("key-esc").assertIsNotEnabled()
    }

    @Test
    fun chatPhoneInputSaysNeedFullNotOffline() {
        TerminalHarness(ctx().copy(role = DeviceRole.Chat)).also { it.show(rule) }
        rule.onAllNodesWithText("Needs Full access on the computer").assertCountEquals(2)
        rule.onNodeWithText("Offline, cannot type").assertDoesNotExist()
    }

    @Test
    fun outputIsDrawnAndKeepsTheDesktopSize() {
        val h = TerminalHarness().also { it.show(rule) }
        h.session.write("hello world\r\n")
        rule.waitForIdle()
        assertTrue(h.vm.view.frame.screenText().first().startsWith("hello world"))
        assertEquals(80, h.vm.view.frame.columns)
    }

    @Test
    fun pinchSavesFontAndDoubleTapForgetsIt() {
        val h = TerminalHarness().also { it.show(rule) }
        h.session.event { it.copy(deskCols = 120, deskRows = 30) }
        rule.waitForIdle()
        rule.onNodeWithTag("term-zoom").performTouchInput {
            pinch(center - Offset(40f, 0f), center - Offset(200f, 0f), center + Offset(40f, 0f), center + Offset(200f, 0f), durationMillis = 300)
        }
        rule.waitForIdle()
        val saved = h.fonts.writes.lastOrNull()
        assertNotNull(saved)
        assertTrue(saved!!.second!! > 0f)
        rule.onNodeWithTag("term-zoom").performTouchInput { doubleClick(center) }
        rule.waitForIdle()
        assertNull(h.fonts.writes.last().second)
    }
}

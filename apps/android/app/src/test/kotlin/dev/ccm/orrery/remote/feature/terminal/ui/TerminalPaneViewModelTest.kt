package dev.ccm.orrery.remote.feature.terminal.ui

import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.ModState
import dev.ccm.orrery.remote.feature.terminal.domain.PaneContext
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneFacts
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class TerminalPaneViewModelTest {
    private val dispatcher = UnconfinedTestDispatcher()

    @Before
    fun setUp() = Dispatchers.setMain(dispatcher)

    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Bed(val vm: TerminalPaneViewModel, val contexts: MutableStateFlow<PaneContext>, val sessions: FakeSessions, val actions: FakeActions, val fonts: FakeFonts) {
        val session: FakeSession
            get() = sessions.opened.last()
    }

    private fun TestScope.bed(context: PaneContext = ctx(), sessions: FakeSessions = FakeSessions(), cached: ByteArray? = null): Bed {
        val contexts = MutableStateFlow(context)
        val actions = FakeActions()
        val fonts = FakeFonts()
        val vm = TerminalPaneViewModel("m1", context.pane.key, context.pane.sessionId, contexts, sessions, actions, fonts, { cached }, CoroutineScope(dispatcher))
        return Bed(vm, contexts, sessions, actions, fonts)
    }

    @Test
    fun attachesOnceAndUserInputClaims() = runTest(dispatcher) {
        val b = bed()
        assertEquals(1, b.sessions.opened.size)
        assertTrue(b.vm.state.value.attached)
        b.vm.sendText("x")
        assertEquals(listOf("x" to true), b.session.inputs)
    }

    @Test
    fun lineInputPastesAndPressesEnter() = runTest(dispatcher) {
        val b = bed()
        assertTrue(b.vm.submitLine("xin chào"))
        assertEquals("xin chào\r", b.session.sent)
        assertFalse(b.vm.submitLine("   "))
    }

    @Test
    fun bracketedPasteWrapsTheLine() = runTest(dispatcher) {
        val b = bed()
        b.session.write("\u001b[?2004h")
        b.vm.submitLine("ls")
        assertEquals("\u001b[200~ls\u001b[201~\r", b.session.sent)
    }

    @Test
    fun extraKeysSendSequencesAndStickyCtrlIsUsedOnce() = runTest(dispatcher) {
        val b = bed()
        for (k in listOf(ExtraKey.Esc, ExtraKey.Tab, ExtraKey.ShiftTab, ExtraKey.CtrlC, ExtraKey.Up, ExtraKey.Enter)) b.vm.pressKey(k)
        assertEquals(listOf("\u001b", "\t", "\u001b[Z", "\u0003", "\u001b[A", "\r"), b.session.inputs.map { it.first })
        b.session.inputs.clear()
        b.vm.pressKey(ExtraKey.Ctrl)
        assertEquals(ModState.Once, b.vm.state.value.mods.ctrl)
        b.vm.sendText("c")
        b.vm.sendText("c")
        assertEquals(listOf("\u0003", "c"), b.session.inputs.map { it.first })
        assertEquals(ModState.Off, b.vm.state.value.mods.ctrl)
    }

    @Test
    fun stickyAltAppliesToExtraKeyArrow() = runTest(dispatcher) {
        val b = bed()
        b.vm.pressKey(ExtraKey.Alt)
        b.vm.pressKey(ExtraKey.Left)
        assertEquals("\u001b[1;3D", b.session.sent)
        assertEquals(ModState.Off, b.vm.state.value.mods.alt)
    }

    @Test
    fun appCursorModeChangesArrows() = runTest(dispatcher) {
        val b = bed()
        b.session.write("\u001b[?1h")
        b.vm.pressKey(ExtraKey.Up)
        assertEquals("\u001bOA", b.session.sent)
    }

    @Test
    fun viewOnlyRoleSendsNothing() = runTest(dispatcher) {
        val b = bed(ctx().copy(role = DeviceRole.Chat))
        b.vm.sendText("x")
        b.vm.pressKey(ExtraKey.Esc)
        assertTrue(b.session.inputs.isEmpty())
        assertFalse(b.vm.state.value.inputEnabled)
    }

    @Test
    fun answerSendsWsKeysWithStatusSinceOnlyWhenCalled() = runTest(dispatcher) {
        val p = pane(rail = "asked")
        val b = bed(PaneContext(p, TerminalPaneFacts(statusSinceMillis = 1234L), READY))
        assertTrue(b.actions.keys.isEmpty())
        for (k in listOf("approve", "2", "deny", "esc")) b.vm.answer(k)
        assertEquals(listOf("approve", "2", "deny", "esc"), b.actions.keys.map { it.second })
        assertTrue(b.actions.keys.all { it.first == "a" && it.third == 1234L })
        assertTrue(b.session.inputs.isEmpty())
    }

    @Test
    fun answerOfflineOrViewOnlyIsIgnoredAndErrorsSurface() = runTest(dispatcher) {
        val b = bed(ctx(pane(rail = "asked"), link = LinkState()))
        b.vm.answer("approve")
        assertTrue(b.actions.keys.isEmpty())
        b.contexts.value = ctx(pane(rail = "asked"))
        b.actions.fail = "busy"
        b.vm.answer("approve")
        assertEquals("busy", b.vm.state.value.actionError)
        b.vm.clearActionError()
        assertNull(b.vm.state.value.actionError)
    }

    @Test
    fun attachLimitIsReported() = runTest(dispatcher) {
        val b = bed(sessions = FakeSessions(error = "limit"))
        assertEquals("limit", b.vm.state.value.error)
        assertFalse(b.vm.state.value.attached)
    }

    @Test
    fun nonTerminalPanesNeverAttach() = runTest(dispatcher) {
        val b = bed(ctx(pane(kind = "file")))
        assertTrue(b.sessions.opened.isEmpty())
    }

    @Test
    fun newSessionIdClosesTheOldStreamAndAttachesAgain() = runTest(dispatcher) {
        val b = bed()
        val first = b.session
        first.write("old screen")
        b.contexts.value = ctx(pane(sessionId = "s2"))
        assertTrue(first.closed)
        assertEquals(2, b.sessions.opened.size)
        assertEquals("s2", b.session.sessionId)
        assertFalse(b.vm.view.frame.screenText().joinToString().contains("old screen"))
        b.contexts.value = ctx(pane(sessionId = "s2", rail = "working"))
        assertEquals(2, b.sessions.opened.size)
    }

    @Test
    fun typingClaimHoldsEightSecondsAfterUse() = runTest(dispatcher) {
        val b = bed()
        b.vm.onInputFocus(true)
        assertTrue(b.vm.state.value.typing)
        b.vm.onInputFocus(false)
        advanceTimeBy(7_000)
        assertTrue(b.vm.state.value.typing)
        advanceTimeBy(1_500)
        assertFalse(b.vm.state.value.typing)
        b.vm.toggleDirect()
        advanceTimeBy(20_000)
        assertTrue(b.vm.state.value.typing)
    }

    @Test
    fun queuedSendOnlyWhileOnlineDropAlways() = runTest(dispatcher) {
        val b = bed()
        b.vm.sendQueued()
        assertEquals(1, b.session.queuedSends)
        b.contexts.value = ctx(link = LinkState())
        b.vm.sendQueued()
        b.vm.dropQueued()
        assertEquals(1, b.session.queuedSends)
        assertEquals(1, b.session.drops)
    }

    @Test
    fun readUsesTheLiveTailOrTheCache() = runTest(dispatcher) {
        val b = bed()
        b.session.tailBytes = "\u001b[31mhello\u001b[0m world\r\nboom error here\r\n".toByteArray()
        b.vm.openRead()
        val doc = b.vm.state.value.read!!
        assertEquals(listOf("hello world", "boom error here"), doc.lines)
        assertEquals(listOf(1), doc.errors)
        b.vm.closeRead()
        assertNull(b.vm.state.value.read)
        val offline = bed(ctx(pane(kind = "file")), cached = "cached\r\n".toByteArray())
        offline.vm.openRead()
        assertEquals(listOf("cached"), offline.vm.state.value.read!!.lines)
        assertTrue(b.session.inputs.isEmpty())
    }

    @Test
    fun fontIsLoadedAndSavedPerPane() = runTest(dispatcher) {
        val b = bed()
        assertNull(b.vm.state.value.savedFont)
        b.vm.saveFont(14f)
        assertEquals(14f, b.vm.state.value.savedFont)
        assertEquals(listOf("a" to 14f), b.fonts.writes)
    }

    @Test
    fun clearingClosesTheSession() = runTest(dispatcher) {
        val b = bed()
        val s = b.session
        val method = androidx.lifecycle.ViewModel::class.java.getDeclaredMethod("onCleared").apply { isAccessible = true }
        method.invoke(b.vm)
        assertTrue(s.closed)
    }

    @Test
    fun aParkedPaneIsWokenOnceThenAttachesWhenItsTerminalAppears() = runTest(dispatcher) {
        val b = bed(ctx(pane(rail = "parked", sessionId = null)))
        assertEquals(listOf("a"), b.actions.woken)
        b.contexts.value = ctx(pane(rail = "parked", sessionId = null, title = "later"))
        assertEquals(1, b.actions.woken.size)
        assertTrue(b.sessions.opened.isEmpty())
        b.contexts.value = ctx(pane(rail = "idle"))
        assertEquals(1, b.sessions.opened.size)
    }

    @Test
    fun aViewOnlyPhoneOrAnOfflineOneDoesNotWakeAPane() = runTest(dispatcher) {
        val parked = pane(rail = "parked", sessionId = null)
        assertTrue(bed(ctx(parked).copy(role = DeviceRole.View)).actions.woken.isEmpty())
        val b = bed(ctx(parked, link = LinkState()))
        assertTrue(b.actions.woken.isEmpty())
        b.contexts.value = ctx(parked)
        assertEquals(listOf("a"), b.actions.woken)
    }
}

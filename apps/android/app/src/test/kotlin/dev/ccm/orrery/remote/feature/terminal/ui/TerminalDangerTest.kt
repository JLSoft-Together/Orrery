package dev.ccm.orrery.remote.feature.terminal.ui

import dev.ccm.orrery.remote.remote.command.DangerRules
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class TerminalDangerTest {
    private val dispatcher = UnconfinedTestDispatcher()

    @Before
    fun setUp() = Dispatchers.setMain(dispatcher)

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun bed(rules: DangerRules): Pair<TerminalPaneViewModel, FakeSessions> {
        val sessions = FakeSessions()
        val contexts = MutableStateFlow(ctx().copy(rules = rules))
        val vm = TerminalPaneViewModel("m1", "p1", null, contexts, sessions, FakeActions(), FakeFonts(), { null }, CoroutineScope(dispatcher))
        return vm to sessions
    }

    @Test
    fun safeLineSendsAtOnceWithoutAsking() = runTest(dispatcher) {
        val (vm, sessions) = bed(DangerRules.of(listOf("rm -rf")))
        assertTrue(vm.submitLine("ls"))
        assertNull(vm.danger.prompt.request.value)
        assertEquals("ls\r", sessions.opened.last().sent)
    }

    @Test
    fun dangerousLineAsksAndCancelSendsNothing() = runTest(dispatcher) {
        val (vm, sessions) = bed(DangerRules.of(listOf("rm -rf")))
        assertFalse(vm.submitLine("rm -rf build"))
        assertNotNull(vm.danger.prompt.request.value)
        assertEquals("", sessions.opened.last().sent)
        vm.danger.prompt.answer(false)
        assertEquals("", sessions.opened.last().sent)
        assertEquals(0, vm.state.value.clearTick)
    }

    @Test
    fun dangerousLineConfirmedSendsOnceAndClearsInput() = runTest(dispatcher) {
        val (vm, sessions) = bed(DangerRules.of(listOf("rm -rf")))
        vm.submitLine("rm -rf build")
        vm.submitLine("rm -rf build")
        vm.danger.prompt.answer(true)
        assertEquals("rm -rf build\r", sessions.opened.last().sent)
        assertEquals(1, vm.state.value.clearTick)
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class TerminalQuickCommandTest {
    private val dispatcher = UnconfinedTestDispatcher()

    @Before
    fun setUp() = Dispatchers.setMain(dispatcher)

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun bed(rules: DangerRules): Pair<TerminalPaneViewModel, FakeSessions> {
        val sessions = FakeSessions()
        val contexts = MutableStateFlow(ctx().copy(rules = rules))
        val vm = TerminalPaneViewModel("m1", "p1", null, contexts, sessions, FakeActions(), FakeFonts(), { null }, CoroutineScope(dispatcher))
        return vm to sessions
    }

    @Test
    fun safeCommandIsTypedWithEnterAndLeavesTheInputBarAlone() = runTest(dispatcher) {
        val (vm, sessions) = bed(DangerRules.of(listOf("rm -rf")))
        assertTrue(vm.sendCommand("git status"))
        assertEquals("git status\r", sessions.opened.last().sent)
        assertEquals(0, vm.state.value.clearTick)
    }

    @Test
    fun dangerousCommandAsksFirstAndKeepsTheInputBar() = runTest(dispatcher) {
        val (vm, sessions) = bed(DangerRules.of(listOf("rm -rf")))
        assertFalse(vm.sendCommand("rm -rf build"))
        assertNotNull(vm.danger.prompt.request.value)
        assertEquals("", sessions.opened.last().sent)
        vm.danger.prompt.answer(true)
        assertEquals("rm -rf build\r", sessions.opened.last().sent)
        assertEquals(0, vm.state.value.clearTick)
    }

    @Test
    fun blankCommandIsIgnored() = runTest(dispatcher) {
        val (vm, sessions) = bed(DangerRules.None)
        assertFalse(vm.sendCommand("  "))
        assertEquals("", sessions.opened.last().sent)
    }
}

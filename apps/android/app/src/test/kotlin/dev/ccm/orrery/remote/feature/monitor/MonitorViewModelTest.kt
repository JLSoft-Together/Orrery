package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.core.prefs.ViewMode
import dev.ccm.orrery.remote.core.prefs.ViewPrefs
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.core.prefs.ViewPrefsStore
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorFilter
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorInput
import dev.ccm.orrery.remote.feature.monitor.domain.RenameOutcome
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorViewModel
import dev.ccm.orrery.remote.feature.monitor.ui.SessionDetailViewModel
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.store.SizeLimit
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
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
class MonitorViewModelTest {
    private val dispatcher = UnconfinedTestDispatcher()

    @Before
    fun setUp() = Dispatchers.setMain(dispatcher)

    @After
    fun tearDown() = Dispatchers.resetMain()

    private class MemoryStore : ViewPrefsStore {
        override suspend fun load() = ViewPrefs()

        override suspend fun save(prefs: ViewPrefs) = Unit
    }

    private fun TestScope.monitor(source: FakeMonitorSource): MonitorViewModel {
        val prefs = ViewPrefsRepository(MemoryStore(), backgroundScope)
        val vm = MonitorViewModel(source, prefs, dispatcher)
        backgroundScope.launch(dispatcher) { vm.state.collect { } }
        return vm
    }

    @Test
    fun loadingUntilFirstSnapshotThenSessionsByUrgency() = runTest {
        val source = FakeMonitorSource()
        source.inputs.value = MonitorInput(link = LinkState(LinkStatus.Handshaking))
        val vm = monitor(source)
        assertNull(vm.state.value.sessions)
        source.inputs.value = MonitorInput(snapshot = scenarioSnapshot(), link = LinkState(LinkStatus.Ready), latencyMs = 12)
        val state = vm.state.value
        assertEquals(listOf("t-b", "t-a", "t-c", "t-d", "t-e"), state.sessions!!.map { it.terminalId })
        assertEquals(5, state.counts[MonitorFilter.All])
        assertEquals(12, state.latencyMs)
        assertEquals("Desk", state.machineName)
    }

    @Test
    fun offlineWithoutSnapshotIsEmptyNotLoading() = runTest {
        val source = FakeMonitorSource()
        source.inputs.value = MonitorInput(link = LinkState(LinkStatus.Offline))
        val vm = monitor(source)
        assertEquals(emptyList<Any>(), vm.state.value.sessions)
    }

    @Test
    fun noSnapshotAfterTenSecondsFailsThenRetryRearms() = runTest {
        val source = FakeMonitorSource()
        source.inputs.value = MonitorInput(link = LinkState(LinkStatus.Handshaking))
        val vm = monitor(source)
        testScheduler.advanceTimeBy(9_000)
        assertFalse(vm.state.value.loadFailed)
        testScheduler.advanceTimeBy(1_500)
        assertTrue(vm.state.value.loadFailed)
        vm.retry()
        assertFalse(vm.state.value.loadFailed)
        assertEquals(1, source.resyncs)
        testScheduler.advanceTimeBy(10_500)
        assertTrue(vm.state.value.loadFailed)
    }

    @Test
    fun snapshotBeforeTimeoutNeverFails() = runTest {
        val source = FakeMonitorSource()
        source.inputs.value = MonitorInput(link = LinkState(LinkStatus.Handshaking))
        val vm = monitor(source)
        source.inputs.value = MonitorInput(snapshot = scenarioSnapshot(), link = LinkState(LinkStatus.Ready))
        testScheduler.advanceTimeBy(20_000)
        assertFalse(vm.state.value.loadFailed)
    }

    @Test
    fun filterNarrowsShownSessions() = runTest {
        val source = FakeMonitorSource()
        source.inputs.value = MonitorInput(snapshot = scenarioSnapshot())
        val vm = monitor(source)
        vm.select(MonitorFilter.Running)
        assertEquals(listOf("t-a", "t-c"), vm.state.value.shown.map { it.terminalId })
        vm.select(MonitorFilter.Waiting)
        assertEquals(listOf("t-b"), vm.state.value.shown.map { it.terminalId })
    }

    @Test
    fun toggleModeFlipsAndSizeNoticesPassThrough() = runTest {
        val source = FakeMonitorSource()
        source.inputs.value = MonitorInput(snapshot = scenarioSnapshot(), limit = SizeLimit("snapshot", 3_000_000))
        val vm = monitor(source)
        assertEquals(ViewMode.Primary, vm.state.value.mode)
        vm.toggleMode()
        assertEquals(ViewMode.Alternate, vm.state.value.mode)
        assertEquals(3_000_000L, vm.state.value.limit!!.bytes)
    }

    @Test
    fun retryResyncs() = runTest {
        val source = FakeMonitorSource()
        val vm = monitor(source)
        vm.retry()
        assertEquals(1, source.resyncs)
    }

    @Test
    fun renameNeedsFullRole() = runTest {
        val source = FakeMonitorSource().apply { roles.value = DeviceRole.Chat }
        source.inputs.value = MonitorInput(snapshot = scenarioSnapshot())
        val vm = monitor(source)
        val seen = mutableListOf<RenameOutcome>()
        backgroundScope.launch(dispatcher) { vm.messages.collect { seen.add(it) } }
        vm.askRename(vm.state.value.sessions!!.first())
        assertNull(vm.state.value.renaming)
        assertEquals(listOf(RenameOutcome.NeedFull), seen)
        assertTrue(source.renames.isEmpty())
    }

    @Test
    fun renameSubmitSendsAliasAndEmptyClearsIt() = runTest {
        val source = FakeMonitorSource()
        source.inputs.value = MonitorInput(snapshot = scenarioSnapshot())
        val vm = monitor(source)
        val target = vm.state.value.sessions!!.first { it.terminalId == "t-a" }
        vm.askRename(target)
        assertEquals("t-a", vm.state.value.renaming!!.terminalId)
        vm.submitRename("Mine")
        assertNull(vm.state.value.renaming)
        vm.askRename(target)
        vm.submitRename("")
        assertEquals(listOf("t-a" to "Mine", "t-a" to null), source.renames)
    }

    @Test
    fun renameFailureIsReportedAndDismissClosesDialog() = runTest {
        val source = FakeMonitorSource().apply { renameResult = RenameOutcome.Denied }
        source.inputs.value = MonitorInput(snapshot = scenarioSnapshot())
        val vm = monitor(source)
        val seen = mutableListOf<RenameOutcome>()
        backgroundScope.launch(dispatcher) { vm.messages.collect { seen.add(it) } }
        val target = vm.state.value.sessions!!.first()
        vm.askRename(target)
        vm.dismissRename()
        assertNull(vm.state.value.renaming)
        vm.askRename(target)
        vm.submitRename("x")
        assertEquals(listOf(RenameOutcome.Denied), seen)
    }

    @Test
    fun detailFindsSessionProjectAndActivity() = runTest {
        val source = FakeMonitorSource()
        source.inputs.value = MonitorInput(snapshot = scenarioSnapshot())
        val vm = SessionDetailViewModel(source, "t-a", dispatcher)
        backgroundScope.launch(dispatcher) { vm.state.collect { } }
        val state = vm.state.value
        assertEquals("claude-code-monitor", state.project)
        assertEquals("t-a", state.session!!.terminalId)
        assertEquals(listOf("e5", "e4", "e2", "e1"), state.activity.map { it.id })
        assertEquals("Desk", state.machineName)
        vm.askRename()
        assertNotNull(vm.state.value.renaming)
        vm.submitRename("n")
        assertEquals(listOf("t-a" to "n"), source.renames)
    }

    @Test
    fun detailForUnknownTerminalStopsLoadingOnceDataArrives() = runTest {
        val source = FakeMonitorSource()
        source.inputs.value = MonitorInput(link = LinkState(LinkStatus.Handshaking))
        val vm = SessionDetailViewModel(source, "gone", dispatcher)
        backgroundScope.launch(dispatcher) { vm.state.collect { } }
        assertTrue(vm.state.value.loading)
        source.inputs.value = MonitorInput(snapshot = scenarioSnapshot())
        assertNull(vm.state.value.session)
        assertEquals(false, vm.state.value.loading)
    }
}

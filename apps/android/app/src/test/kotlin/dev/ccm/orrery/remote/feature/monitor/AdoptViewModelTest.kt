package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.core.prefs.ViewPrefs
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.core.prefs.ViewPrefsStore
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptPhase
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptReply
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorInput
import dev.ccm.orrery.remote.feature.monitor.ui.MonitorViewModel
import dev.ccm.orrery.remote.feature.monitor.ui.SessionDetailViewModel
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import kotlinx.serialization.json.jsonPrimitive
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class AdoptViewModelTest {
    private val dispatcher = UnconfinedTestDispatcher()

    @Before
    fun setUp() = Dispatchers.setMain(dispatcher)

    @After
    fun tearDown() = Dispatchers.resetMain()

    private class MemoryStore : ViewPrefsStore {
        override suspend fun load() = ViewPrefs()

        override suspend fun save(prefs: ViewPrefs) = Unit
    }

    private fun source(role: DeviceRole) = FakeMonitorSource().apply {
        roles.value = role
        inputs.value = MonitorInput(snapshot = scenarioSnapshot(), link = LinkState(LinkStatus.Ready))
        adoptReply = { fields ->
            when (fields["op"]?.jsonPrimitive?.content) {
                "list" -> AdoptReply.Ok(json("""{"ok":true,"external":["t-c"]}"""))
                "start" -> AdoptReply.Ok(json("""{"ok":true,"plan":"idle","terminalId":"t-c","title":"Refactor AdsGate","stamp":5}"""))
                else -> AdoptReply.Ok(json("""{"ok":true,"flow":"f1","stage":"open"}"""))
            }
        }
    }

    private fun TestScope.monitor(source: FakeMonitorSource): MonitorViewModel {
        val vm = MonitorViewModel(source, ViewPrefsRepository(MemoryStore(), backgroundScope), dispatcher)
        backgroundScope.launch(dispatcher) { vm.state.collect { } }
        return vm
    }

    @Test
    fun viewRoleNeverListsAndShowsNothing() = runTest {
        val src = source(DeviceRole.View)
        val vm = monitor(src)
        assertTrue(vm.state.value.external.isEmpty())
        assertFalse(vm.state.value.canAdopt)
        vm.openAdopt(vm.state.value.sessions!!.first { it.terminalId == "t-c" })
        assertNull(vm.adopt.value)
        assertTrue(src.adoptSent.isEmpty())
    }

    @Test
    fun chatRoleSeesExternalAndConfirmSendsTheStamp() = runTest {
        val src = source(DeviceRole.Chat)
        val vm = monitor(src)
        assertEquals(setOf("t-c"), vm.state.value.external)
        assertTrue(vm.state.value.adoptable("t-c"))
        assertFalse(vm.state.value.adoptable("t-a"))
        vm.openAdopt(vm.state.value.sessions!!.first { it.terminalId == "t-c" })
        assertEquals(AdoptPhase.Ask, vm.adopt.value?.phase)
        vm.adoptActions.onConfirm()
        assertEquals(AdoptPhase.Opened, vm.adopt.value?.phase)
        assertEquals(json("""{"op":"confirm","terminalId":"t-c","stamp":5}"""), src.adoptSent.last())
        vm.adoptActions.onClose()
        assertNull(vm.adopt.value)
    }

    @Test
    fun detailShowsTheButtonOnlyForAnExternalSession() = runTest {
        val src = source(DeviceRole.Full)
        val external = SessionDetailViewModel(src, "t-c", dispatcher)
        val local = SessionDetailViewModel(src, "t-a", dispatcher)
        backgroundScope.launch(dispatcher) { external.state.collect { } }
        backgroundScope.launch(dispatcher) { local.state.collect { } }
        assertTrue(external.state.value.adoptable)
        assertFalse(local.state.value.adoptable)
        external.openAdopt()
        assertEquals(AdoptPhase.Ask, external.adopt.value?.phase)
        local.openAdopt()
        assertNull(local.adopt.value)
    }
}

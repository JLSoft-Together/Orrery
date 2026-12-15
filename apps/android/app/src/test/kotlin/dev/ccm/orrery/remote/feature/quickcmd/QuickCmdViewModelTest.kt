package dev.ccm.orrery.remote.feature.quickcmd

import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.prompts.domain.SavedPrompt
import dev.ccm.orrery.remote.feature.quickcmd.data.QuickPinStore
import dev.ccm.orrery.remote.feature.quickcmd.ui.QuickCmdViewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

class MemoryPins : QuickPinStore {
    val state = MutableStateFlow<Map<String, Set<String>>>(emptyMap())

    override fun observe(machineId: String): Flow<Set<String>> = state.map { it[machineId].orEmpty() }

    override fun write(machineId: String, pins: Set<String>) {
        state.value = state.value + (machineId to pins)
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class QuickCmdViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun cmd(body: String, id: String = "c1") = SavedPrompt(id, "Run", body, kind = "command")

    @Test
    fun commandWithOnlyTheBranchVariableIsReadyAtOnce() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val vm = QuickCmdViewModel("m", MemoryPins())
        vm.setBranch("feat/x")
        assertEquals("git pull origin feat/x", vm.prepare(cmd("git pull origin {branch}")))
        assertNull(vm.ask.value)
        vm.viewModelScope.cancel()
    }

    @Test
    fun missingVariableOpensAnAskAndOnlyACompleteOneSends() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val vm = QuickCmdViewModel("m", MemoryPins())
        vm.setBranch("main")
        assertNull(vm.prepare(cmd("open {file} on {branch}")))
        val ask = vm.ask.value!!
        assertEquals(listOf("file"), ask.missing)
        assertNull(vm.confirmAsk())
        assertNotNull(vm.ask.value)
        vm.fill("file", " a.kt ")
        assertEquals("open a.kt on main", vm.confirmAsk())
        assertNull(vm.ask.value)
        vm.viewModelScope.cancel()
    }

    @Test
    fun answeredValueIsRememberedAndPrefilledNextTime() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val vm = QuickCmdViewModel("m", MemoryPins())
        vm.prepare(cmd("cat {file}"))
        vm.fill("file", "a.kt")
        vm.confirmAsk()
        assertEquals("cat a.kt", vm.prepare(cmd("cat {file}")))
        vm.viewModelScope.cancel()
    }

    @Test
    fun cancelAskSendsNothing() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val vm = QuickCmdViewModel("m", MemoryPins())
        vm.prepare(cmd("cat {file}"))
        vm.cancelAsk()
        assertNull(vm.ask.value)
        assertNull(vm.confirmAsk())
        vm.viewModelScope.cancel()
    }

    @Test
    fun pinsPersistPerMachineAndToggle() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val store = MemoryPins()
        val vm = QuickCmdViewModel("m", store)
        runCurrent()
        vm.togglePin("c1")
        runCurrent()
        assertEquals(setOf("c1"), vm.pins.value)
        assertEquals(setOf("c1"), store.state.value["m"])
        vm.togglePin("c1")
        runCurrent()
        assertFalse("c1" in vm.pins.value)
        vm.viewModelScope.cancel()
    }
}

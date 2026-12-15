package dev.ccm.orrery.remote.feature.settings.ui

import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class SettingsViewModelTest {
    @After
    fun tearDown() = kotlinx.coroutines.Dispatchers.resetMain()

    private fun TestScope.vm(source: FakeSettingsSource, machineId: String = "a"): Pair<SettingsViewModel, () -> SettingsUiState> {
        kotlinx.coroutines.Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val vm = SettingsViewModel(machineId, source)
        var last = SettingsUiState()
        vm.state.onEach { last = it }.launchIn(backgroundScope)
        runCurrent()
        return vm to { last }
    }

    @Test
    fun themeChangeIsPersistedAndShown() = runTest {
        val source = FakeSettingsSource(twoMachines())
        val (vm, state) = vm(source)
        vm.setTheme("dark")
        runCurrent()
        assertEquals(listOf("theme:dark"), source.calls)
        assertEquals("dark", state().look.theme)
    }

    @Test
    fun languageAndFollowDesktopGoToThePrefs() = runTest {
        val source = FakeSettingsSource(twoMachines())
        val (vm, state) = vm(source)
        vm.setLanguage("vi")
        vm.setFollowDesktop(true)
        runCurrent()
        assertEquals(listOf("language:vi", "follow:true"), source.calls)
        assertEquals("vi", state().look.language)
        assertTrue(state().look.followDesktop)
    }

    @Test
    fun textScaleIsSavedOnTheViewModelScope() = runTest {
        val source = FakeSettingsSource(twoMachines())
        val (vm, state) = vm(source)
        vm.setTextScale(1.3f)
        advanceTimeBy(1)
        runCurrent()
        assertEquals(1.3f, state().look.textScale)
    }

    @Test
    fun forgetNeedsConfirmAndCancelKeepsTheMachine() = runTest {
        val source = FakeSettingsSource(twoMachines())
        val (vm, state) = vm(source)
        vm.askForget("b")
        runCurrent()
        assertEquals("b", state().forgetTarget?.id)
        assertTrue(source.calls.isEmpty())
        vm.cancelForget()
        runCurrent()
        assertNull(state().forgetTarget)
        assertTrue(source.calls.isEmpty())
        assertEquals(2, state().machines.size)
    }

    @Test
    fun confirmedForgetRemovesTheMachineWithoutLeavingForOthers() = runTest {
        val source = FakeSettingsSource(twoMachines())
        val (vm, state) = vm(source)
        var left = false
        vm.askForget("b")
        runCurrent()
        vm.confirmForget { left = true }
        runCurrent()
        assertEquals(listOf("forget:b"), source.calls)
        assertEquals(listOf("a"), state().machines.map { it.id })
        assertNull(state().forgetTarget)
        assertFalse(left)
    }

    @Test
    fun forgettingTheCurrentMachineLeavesTheScreen() = runTest {
        val source = FakeSettingsSource(twoMachines())
        val (vm, _) = vm(source)
        var left = false
        vm.askForget("a")
        runCurrent()
        vm.confirmForget { left = true }
        runCurrent()
        assertTrue(left)
    }

    @Test
    fun confirmWithoutATargetDoesNothing() = runTest {
        val source = FakeSettingsSource(twoMachines())
        val (vm, _) = vm(source)
        vm.confirmForget { error("must not leave") }
        runCurrent()
        assertTrue(source.calls.isEmpty())
    }
}

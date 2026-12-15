package dev.ccm.orrery.remote.feature.terminal.ui

import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysConfig
import dev.ccm.orrery.remote.feature.terminal.domain.ModState
import dev.ccm.orrery.remote.feature.terminal.domain.PaneKeyKind
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class TerminalPaneViewModelKeysTest {
    @Before
    fun setUp() = Dispatchers.setMain(UnconfinedTestDispatcher())

    @After
    fun tearDown() = Dispatchers.resetMain()

    @Test
    fun newKeysEncodeToTheRightBytes() {
        val h = TerminalHarness()
        val cases = listOf(
            ExtraKey.Home to "\u001b[H",
            ExtraKey.End to "\u001b[F",
            ExtraKey.PageUp to "\u001b[5~",
            ExtraKey.PageDown to "\u001b[6~",
            ExtraKey.Delete to "\u001b[3~",
            ExtraKey.Backspace to "\u007f",
            ExtraKey.CtrlD to "\u0004",
            ExtraKey.CtrlZ to "\u001a",
            ExtraKey.CtrlL to "\u000c",
            ExtraKey.CtrlR to "\u0012",
            ExtraKey.Pipe to "|",
            ExtraKey.Slash to "/",
            ExtraKey.Tilde to "~",
            ExtraKey.Dash to "-",
            ExtraKey.Redirect to ">",
        )
        for ((key, bytes) in cases) {
            h.session.inputs.clear()
            h.vm.pressKey(key)
            assertEquals(key.id, bytes, h.session.sent)
        }
    }

    @Test
    fun aSymbolKeyAfterStickyCtrlConsumesItButControlKeysDoNot() {
        val h = TerminalHarness()
        h.vm.pressKey(ExtraKey.Ctrl)
        h.vm.pressKey(ExtraKey.CtrlD)
        assertEquals(ModState.Once, h.vm.state.value.mods.ctrl)
        assertEquals("\u0004", h.session.sent)
    }

    @Test
    fun agentPaneUsesTheAgentSetAndShellPaneTheShellSet() {
        assertEquals(ExtraKeysConfig.AGENT_DEFAULT, TerminalHarness().vm.state.value.keys)
        val shell = TerminalHarness(ctx(pane().copy(agent = null)))
        assertEquals(PaneKeyKind.Shell, shell.vm.state.value.keyKind)
        assertEquals(ExtraKeysConfig.SHELL_DEFAULT, shell.vm.state.value.keys)
    }

    @Test
    fun savedKeysReplaceTheDefaultsAndResetBringsThemBack() {
        val store = MemoryKeyStore()
        val h = TerminalHarness(keyStore = store)
        h.vm.saveKeys(listOf(ExtraKey.CtrlC, ExtraKey.Esc))
        assertEquals(listOf(ExtraKey.CtrlC, ExtraKey.Esc), h.vm.state.value.keys)
        assertEquals(null, store.saved.value[PaneKeyKind.Shell])
        h.vm.resetKeys()
        assertEquals(ExtraKeysConfig.AGENT_DEFAULT, h.vm.state.value.keys)
    }

    @Test
    fun savedKeysSurviveANewViewModel() {
        val store = MemoryKeyStore()
        TerminalHarness(keyStore = store).vm.saveKeys(listOf(ExtraKey.Pipe, ExtraKey.Tab))
        val reopened = TerminalHarness(keyStore = store)
        assertTrue(reopened.vm.state.value.keys == listOf(ExtraKey.Pipe, ExtraKey.Tab))
    }

    @Test
    fun changingThePaneKindSwitchesTheSavedSet() {
        val store = MemoryKeyStore()
        store.write(PaneKeyKind.Shell, listOf(ExtraKey.Home))
        val h = TerminalHarness(keyStore = store)
        assertEquals(ExtraKeysConfig.AGENT_DEFAULT, h.vm.state.value.keys)
        h.contexts.value = ctx(pane().copy(agent = null))
        assertEquals(listOf(ExtraKey.Home), h.vm.state.value.keys)
    }
}

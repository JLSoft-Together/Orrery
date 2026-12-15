package dev.ccm.orrery.remote.feature.machinestate.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.machinestate.FakeStateSource
import dev.ccm.orrery.remote.feature.machinestate.data.StateMachine
import dev.ccm.orrery.remote.feature.machinestate.stateFeed
import dev.ccm.orrery.remote.feature.machinestate.stateReply
import dev.ccm.orrery.remote.feature.pipeline.jsonOf
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import kotlinx.coroutines.Dispatchers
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
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class MachineStateViewModelTest {
    @After
    fun tearDown() = Dispatchers.resetMain()

    private class Probe(val vm: MachineStateViewModel) {
        val toasts = mutableListOf<UiText>()
        val ui: MachineStatesUi
            get() = vm.ui.value

        fun card(id: String = "m1") = ui.cards.first { it.id == id }
    }

    private fun TestScope.probe(source: FakeStateSource): Probe {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val vm = MachineStateViewModel(source)
        val probe = Probe(vm)
        vm.toasts.onEach { probe.toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        return probe
    }

    private fun Probe.loaded(id: String = "m1") = (card(id).body as CardBody.Loaded).state

    @Test
    fun cardStartsLoadingThenShowsTheState() = runTest {
        Dispatchers.setMain(StandardTestDispatcher(testScheduler))
        val source = FakeStateSource()
        val vm = MachineStateViewModel(source)
        runCurrent()
        val card = vm.ui.value.cards.single()
        assertEquals("Fake Desktop", card.label)
        assertTrue(card.body is CardBody.Loaded)
        assertEquals(listOf("m1"), source.fetched)
    }

    @Test
    fun everyMachineLoadsOnItsOwn() = runTest {
        val source = FakeStateSource(listOf(StateMachine("m1", "A"), StateMachine("m2", "B")))
        source.reply = { id -> if (id == "m2") CommandResult.Failed(CommandError("timeout", null, null)) else CommandResult.Ok(stateReply()) }
        val p = probe(source)
        assertTrue(p.card("m1").body is CardBody.Loaded)
        assertTrue(p.card("m2").body is CardBody.Error)
    }

    @Test
    fun errorRetryRecovers() = runTest {
        val source = FakeStateSource()
        source.reply = { CommandResult.Failed(CommandError("timeout", null, null)) }
        val p = probe(source)
        assertEquals(CardBody.Error(UiText.Res(R.string.err_timeout)), p.card().body)
        source.reply = { CommandResult.Ok(stateReply()) }
        p.vm.retry("m1")
        runCurrent()
        assertEquals(4, p.loaded().panes)
    }

    @Test
    fun handoffSendsExactPayloadAndToasts() = runTest {
        val source = FakeStateSource()
        val p = probe(source)
        p.vm.handoff("m1", "Orrery")
        runCurrent()
        val sent = source.commands.calls.single()
        assertEquals("ws.handoff", sent.first)
        assertEquals("""{"paneKey":"p1","name":"HANDOFF-2026-12-15-1000.md"}""", sent.second.toString())
        assertTrue(p.card().sending.isEmpty())
        assertEquals(listOf<UiText>(UiText.Res(R.string.ms_prefilled)), p.toasts)
    }

    @Test
    fun severalAgentsAskWhichPane() = runTest {
        val source = FakeStateSource()
        source.reply = { CommandResult.Ok(stateReply(agents = 2)) }
        val p = probe(source)
        p.vm.handoff("m1", "Orrery")
        runCurrent()
        val pick = p.ui.pick!!
        assertEquals(listOf("Claude 1", "Codex 2"), pick.targets.map { it.title })
        assertTrue(source.commands.calls.isEmpty())
        p.vm.pickPane("p2")
        runCurrent()
        assertNull(p.ui.pick)
        assertEquals("p2", source.commands.calls.single().second!!["paneKey"].toString().trim('"'))
    }

    @Test
    fun dismissPickSendsNothing() = runTest {
        val source = FakeStateSource()
        source.reply = { CommandResult.Ok(stateReply(agents = 2)) }
        val p = probe(source)
        p.vm.handoff("m1", "Orrery")
        p.vm.dismissPick()
        runCurrent()
        assertNull(p.ui.pick)
        assertTrue(source.commands.calls.isEmpty())
    }

    @Test
    fun aPhoneWithoutFullRoleCannotHandoff() = runTest {
        val source = FakeStateSource(feeds = mapOf("m1" to stateFeed("chat")))
        val p = probe(source)
        assertFalse(p.card().full)
        p.vm.handoff("m1", "Orrery")
        runCurrent()
        assertTrue(source.commands.calls.isEmpty())
        assertEquals(listOf<UiText>(UiText.Res(R.string.role_need_full)), p.toasts)
    }

    @Test
    fun confirmAndCancelledRepliesChooseTheToast() = runTest {
        val source = FakeStateSource()
        val p = probe(source)
        source.commands.reply = jsonOf("""{"ok":true,"confirm":{"cid":"c1"}}""")
        p.vm.handoff("m1", "Orrery")
        runCurrent()
        source.commands.reply = jsonOf("""{"ok":true,"cancelled":true}""")
        p.vm.handoff("m1", "Orrery")
        runCurrent()
        assertEquals(listOf<UiText>(UiText.Res(R.string.v_wait_confirm)), p.toasts)
    }

    @Test
    fun desktopErrorCodeShowsItsText() = runTest {
        val source = FakeStateSource()
        val p = probe(source)
        source.commands.failure = CommandError("notFound", null, null)
        p.vm.handoff("m1", "Orrery")
        runCurrent()
        assertEquals(listOf<UiText>(UiText.Res(R.string.err_not_found)), p.toasts)
        assertTrue(p.card().sending.isEmpty())
    }

    @Test
    fun refreshReloadsEveryMachineAndClearsTheFlag() = runTest {
        val source = FakeStateSource(listOf(StateMachine("m1", "A"), StateMachine("m2", "B")))
        val p = probe(source)
        p.vm.refresh()
        runCurrent()
        assertTrue(p.ui.refreshing)
        advanceTimeBy(700)
        runCurrent()
        assertFalse(p.ui.refreshing)
        assertEquals(4, source.fetched.size)
        assertNotNull(p.ui.cards.firstOrNull())
    }

    @Test
    fun aMachineThatAppearsLaterLoads() = runTest {
        val source = FakeStateSource(emptyList())
        val p = probe(source)
        assertTrue(p.ui.cards.isEmpty())
        source.machineFlow.value = listOf(StateMachine("m9", "New"))
        runCurrent()
        assertEquals(listOf("m9"), source.fetched)
    }
}

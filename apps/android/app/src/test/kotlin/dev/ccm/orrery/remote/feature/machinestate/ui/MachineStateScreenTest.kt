package dev.ccm.orrery.remote.feature.machinestate.ui

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.machinestate.FakeStateSource
import dev.ccm.orrery.remote.feature.machinestate.stateFeed
import dev.ccm.orrery.remote.feature.machinestate.stateReply
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestCoroutineScheduler
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@OptIn(ExperimentalCoroutinesApi::class)
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w390dp-h1200dp-xxhdpi")
class MachineStateScreenTest {
    @get:Rule
    val rule = createComposeRule()

    private val scheduler = TestCoroutineScheduler()
    private val pipelines = mutableListOf<String>()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun show(source: FakeStateSource) {
        Dispatchers.setMain(StandardTestDispatcher(scheduler))
        val vm = MachineStateViewModel(source)
        rule.setContent {
            OrreryTheme(darkTheme = false) {
                MachineStateScreen(vm, onBack = {}, onPipeline = { pipelines += it }, nowClock = { 1_765_800_000_000L + 5 * 60_000L })
            }
        }
        settle()
    }

    private fun settle() {
        scheduler.runCurrent()
        rule.waitForIdle()
        scheduler.runCurrent()
        rule.waitForIdle()
    }

    @Test
    fun showsTheCardAndSendsHandoffWithPaneAndName() {
        val source = FakeStateSource()
        show(source)
        rule.onNodeWithText("4 panes").assertIsDisplayed()
        rule.onNodeWithText("Orrery").assertIsDisplayed()
        rule.onNodeWithText("master").assertIsDisplayed()
        rule.onNodeWithText("Pipeline: 3 phases left").assertIsDisplayed()
        rule.onNodeWithText("HANDOFF-2026-12-15-1000.md, 5m ago").assertIsDisplayed()
        rule.onNodeWithTag("handoff-Orrery").performClick()
        settle()
        val sent = source.commands.calls.single()
        assertEquals("ws.handoff", sent.first)
        assertEquals("""{"paneKey":"p1","name":"HANDOFF-2026-12-15-1000.md"}""", sent.second.toString())
        rule.onNodeWithText("Filled in on the computer. Press Enter there to run.").assertIsDisplayed()
    }

    @Test
    fun severalAgentPanesAskWhichOne() {
        val source = FakeStateSource()
        source.reply = { CommandResult.Ok(stateReply(agents = 2)) }
        show(source)
        rule.onNodeWithTag("handoff-Orrery").performClick()
        settle()
        rule.onNodeWithText("Pick a pane").assertIsDisplayed()
        rule.onNodeWithTag("handoff-pane-p2").performClick()
        settle()
        assertEquals("""{"paneKey":"p2","name":"HANDOFF-2026-12-15-1000.md"}""", source.commands.calls.single().second.toString())
    }

    @Test
    fun aPhoneWithoutFullRoleHasTheButtonLocked() {
        val source = FakeStateSource(feeds = mapOf("m1" to stateFeed("chat")))
        show(source)
        rule.onNodeWithText("Needs Full access for this phone.").assertIsDisplayed()
        rule.onNodeWithTag("handoff-Orrery").assertIsNotEnabled()
        assertTrue(source.commands.calls.isEmpty())
    }

    @Test
    fun errorShowsRetryInPlaceAndRecovers() {
        val source = FakeStateSource()
        source.reply = { CommandResult.Failed(CommandError("timeout", null, null)) }
        show(source)
        rule.onNodeWithTag("state-error").assertIsDisplayed()
        source.reply = { CommandResult.Ok(stateReply()) }
        rule.onNodeWithText("Retry").performClick()
        settle()
        rule.onNodeWithText("Orrery").assertIsDisplayed()
    }

    @Test
    fun pipelineButtonOpensTheBoardOfThatMachine() {
        show(FakeStateSource())
        rule.onNodeWithTag("state-pipeline-m1").performClick()
        assertEquals(listOf("m1"), pipelines)
    }

    @Test
    fun noMachinesShowsTheEmptyState() {
        show(FakeStateSource(emptyList()))
        rule.onNodeWithText("No paired machine.").assertIsDisplayed()
    }
}

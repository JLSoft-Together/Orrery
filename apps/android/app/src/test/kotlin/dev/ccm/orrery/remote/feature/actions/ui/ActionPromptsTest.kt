package dev.ccm.orrery.remote.feature.actions.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.feature.actions.api.DangerConfirmHost
import dev.ccm.orrery.remote.feature.actions.api.DangerController
import dev.ccm.orrery.remote.feature.actions.api.MenuChoices
import dev.ccm.orrery.remote.feature.actions.api.RecordingCommands
import dev.ccm.orrery.remote.feature.actions.api.StopController
import dev.ccm.orrery.remote.feature.actions.api.StopOutcome
import dev.ccm.orrery.remote.feature.actions.api.StopPromptHost
import dev.ccm.orrery.remote.feature.actions.api.StopResult
import dev.ccm.orrery.remote.feature.actions.api.StopTarget
import dev.ccm.orrery.remote.remote.command.DangerRules
import dev.ccm.orrery.remote.remote.command.DangerVerdict
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.RemoteMenuKind
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w360dp-h800dp-xxhdpi")
class ActionPromptsTest {
    @get:Rule
    val rule = createComposeRule()

    private val scope = CoroutineScope(Dispatchers.Unconfined)

    @After
    fun tearDown() = scope.cancel()

    private val target = StopTarget("p1", "Fix tests", running = true, sinceMillis = 5L)

    private fun showStop(commands: RecordingCommands): Pair<StopController, MutableList<StopResult?>> {
        val controller = StopController(commands, { true }, { "Mac" }, { })
        val results = mutableListOf<StopResult?>()
        rule.setContent { OrreryTheme(darkTheme = false) { StopPromptHost(controller) } }
        scope.launch { results += controller.stop(target) }
        rule.waitForIdle()
        return controller to results
    }

    @Test
    fun stopPromptCancelSendsNothing() {
        val commands = RecordingCommands()
        val (_, results) = showStop(commands)
        rule.onNodeWithText("Stop this agent?").assertIsDisplayed()
        rule.onNodeWithTag("stop-prompt-cancel").performClick()
        rule.waitForIdle()
        assertEquals(StopOutcome.Cancelled, results.single()!!.outcome)
        assertTrue(commands.calls.isEmpty())
        rule.onNodeWithTag("stop-prompt").assertDoesNotExist()
    }

    @Test
    fun stopPromptConfirmSendsOnce() {
        val commands = RecordingCommands()
        val (_, results) = showStop(commands)
        rule.onNodeWithTag("stop-prompt-confirm").performClick()
        rule.waitForIdle()
        assertEquals(StopOutcome.Sent, results.single()!!.outcome)
        assertEquals("ws.keys", commands.calls.single().first)
    }

    @Test
    fun dangerCancelSendsNothing() {
        val controller = DangerController()
        val rules = DangerRules.of(listOf("""\brm\s+-rf\b"""))
        val verdicts = mutableListOf<DangerVerdict>()
        val sent = mutableListOf<String>()
        rule.setContent { OrreryTheme(darkTheme = false) { DangerConfirmHost(controller) } }
        scope.launch {
            val v = controller.check(rules, "rm -rf build")
            verdicts += v
            if (v != DangerVerdict.Cancelled) sent += "rm -rf build"
        }
        rule.waitForIdle()
        rule.onNodeWithTag("danger-command").assertIsDisplayed()
        rule.onNodeWithTag("danger-cancel").performClick()
        rule.waitForIdle()
        assertEquals(listOf(DangerVerdict.Cancelled), verdicts)
        assertTrue(sent.isEmpty())
    }

    @Test
    fun dangerConfirmAuthorises() {
        val controller = DangerController()
        val verdicts = mutableListOf<DangerVerdict>()
        rule.setContent { OrreryTheme(darkTheme = false) { DangerConfirmHost(controller) } }
        scope.launch { verdicts += controller.check(DangerRules.of(listOf("drop")), "DROP TABLE x") }
        rule.waitForIdle()
        rule.onNodeWithTag("danger-confirm-send").performClick()
        rule.waitForIdle()
        assertEquals(listOf(DangerVerdict.Authed), verdicts)
    }

    private fun menu(sig: String, vararg labels: String) =
        RemoteMenu(sig, RemoteMenuKind.Permission, "Run?", labels.mapIndexed { i, l -> RemoteMenuItem(i + 1, l) } + RemoteMenuItem(9, "Other", other = true))

    @Test
    fun menuChoicesSendOnlyOnExplicitTap() {
        val picks = mutableListOf<String>()
        var current by mutableStateOf(menu("s1", "Yes", "No"))
        var enabled by mutableStateOf(true)
        rule.setContent { OrreryTheme(darkTheme = false) { MenuChoices(current, enabled, onPick = { picks += "${current.sig}:${it.index}" }) } }
        rule.waitForIdle()
        current = menu("s2", "Allow", "Deny", "Always")
        rule.waitForIdle()
        current = menu("s3", "Yes")
        rule.waitForIdle()
        assertTrue(picks.isEmpty())
        rule.onNodeWithTag("menu-choice-9").assertDoesNotExist()
        rule.onNodeWithTag("menu-choice-1").performClick()
        assertEquals(listOf("s3:1"), picks)
        enabled = false
        rule.waitForIdle()
        rule.onNodeWithTag("menu-choice-1").assertIsNotEnabled()
    }
}

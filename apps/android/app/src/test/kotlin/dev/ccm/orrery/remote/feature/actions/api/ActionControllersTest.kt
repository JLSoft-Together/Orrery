package dev.ccm.orrery.remote.feature.actions.api

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.DangerRules
import dev.ccm.orrery.remote.remote.command.DangerVerdict
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.RemoteMenuKind
import dev.ccm.orrery.remote.remote.link.LinkState
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RecordingCommands(var failure: CommandError? = null) : MachineCommands {
    val calls = mutableListOf<Pair<String, JsonObject?>>()
    override val link: LinkState = LinkState()

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
        calls += type to fields
        return failure?.let { CommandResult.Failed(it) } ?: CommandResult.Ok(buildJsonObject { })
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class ActionControllersTest {
    private val target = StopTarget("p1", "Fix tests", running = true, sinceMillis = 42L)

    private fun stopper(commands: RecordingCommands, toasts: MutableList<UiText>, online: () -> Boolean = { true }) =
        StopController(commands, online, { "Mac" }, { toasts += it })

    @Test
    fun stopAsksThenSendsEscKeysWithSince() = runTest {
        val commands = RecordingCommands()
        val toasts = mutableListOf<UiText>()
        val c = stopper(commands, toasts)
        val job = async { c.stop(target) }
        runCurrent()
        assertEquals(target, c.prompt.request.value)
        assertTrue(commands.calls.isEmpty())
        c.prompt.answer(true)
        assertEquals(StopOutcome.Sent, job.await()!!.outcome)
        assertNull(c.prompt.request.value)
        val (type, fields) = commands.calls.single()
        assertEquals("ws.keys", type)
        assertEquals(JsonPrimitive("stop"), fields!!["keys"])
        assertEquals(JsonPrimitive(42L), fields["since"])
        assertEquals(listOf<UiText>(UiText.Res(R.string.chat_stopped)), toasts)
    }

    @Test
    fun stopCancelSendsNothingAndSaysNothing() = runTest {
        val commands = RecordingCommands()
        val toasts = mutableListOf<UiText>()
        val c = stopper(commands, toasts)
        val job = async { c.stop(target) }
        runCurrent()
        c.prompt.answer(false)
        assertEquals(StopOutcome.Cancelled, job.await()!!.outcome)
        assertTrue(commands.calls.isEmpty())
        assertTrue(toasts.isEmpty())
    }

    @Test
    fun secondStopWhileAskingIsIgnored() = runTest {
        val commands = RecordingCommands()
        val c = stopper(commands, mutableListOf())
        val first = async { c.stop(target) }
        runCurrent()
        assertNull(c.stop(target))
        c.prompt.answer(true)
        first.await()
        assertEquals(1, commands.calls.size)
    }

    @Test
    fun stopOfflineAndNotRunningToastWithoutAsking() = runTest {
        val commands = RecordingCommands()
        val toasts = mutableListOf<UiText>()
        stopper(commands, toasts, online = { false }).stop(target)
        stopper(commands, toasts).stop(target.copy(running = false))
        assertEquals(listOf<UiText>(UiText.Res(R.string.stop_offline), UiText.Res(R.string.stop_not_running)), toasts)
        assertTrue(commands.calls.isEmpty())
    }

    @Test
    fun stopRoleDeniedShowsRoleToast() = runTest {
        val commands = RecordingCommands(CommandError("denied", "role", null))
        val toasts = mutableListOf<UiText>()
        val c = stopper(commands, toasts)
        val job = async { c.stop(target) }
        runCurrent()
        c.prompt.answer(true)
        assertEquals(StopOutcome.Failed, job.await()!!.outcome)
        assertEquals(listOf<UiText>(UiText.Res(R.string.err_role_denied)), toasts)
    }

    @Test
    fun dangerAsksThroughPromptOnlyOnMatch() = runTest {
        val rules = DangerRules.of(listOf("""\brm\s+-rf\b"""))
        val c = DangerController()
        assertEquals(DangerVerdict.Safe, c.check(rules, "ls"))
        assertNull(c.prompt.request.value)
        val cancel = async { c.check(rules, "rm -rf build") }
        runCurrent()
        assertEquals(DangerAsk("rm -rf build", """\brm\s+-rf\b"""), c.prompt.request.value)
        c.prompt.answer(false)
        assertEquals(DangerVerdict.Cancelled, cancel.await())
        val ok = async { c.check(rules, "rm -rf build") }
        runCurrent()
        c.prompt.answer(true)
        assertEquals(DangerVerdict.Authed, ok.await())
    }

    @Test
    fun dangerUsesDeviceAuthenticatorWhenGiven() = runTest {
        val rules = DangerRules.of(listOf("drop"))
        val asked = mutableListOf<DangerAsk>()
        val c = DangerController { asked += it; AuthOutcome.NotAvailable }
        assertEquals(DangerVerdict.Authed, c.check(rules, "drop table"))
        assertEquals(1, asked.size)
        assertNull(c.prompt.request.value)
    }

    private val menu = RemoteMenu("s1", RemoteMenuKind.Ask, "Pick", listOf(RemoteMenuItem(1, "Alpha"), RemoteMenuItem(2, "Beta")))

    @Test
    fun menuSendsAfterUndoWindowExpires() = runTest {
        val commands = RecordingCommands()
        val toasts = mutableListOf<UiText>()
        val a = MenuAnswerer(commands, { "Mac" }, { toasts += it })
        val job = async { a.answer("p1", menu, "s1", 2) }
        runCurrent()
        assertEquals(UiText.Res(R.string.chat_picked, listOf("Beta")), a.undo.request.value)
        assertTrue(commands.calls.isEmpty())
        advanceTimeBy(MENU_UNDO_MILLIS + 1)
        assertEquals(MenuOutcome.Sent, job.await())
        assertNull(a.undo.request.value)
        val (type, fields) = commands.calls.single()
        assertEquals("ws.menu", type)
        assertEquals(JsonPrimitive(2), fields!!["index"])
        assertEquals(JsonPrimitive("s1"), fields["sig"])
        assertTrue(toasts.isEmpty())
    }

    @Test
    fun menuUndoSendsNothing() = runTest {
        val commands = RecordingCommands()
        val a = MenuAnswerer(commands, { "Mac" }, { })
        val job = async { a.answer("p1", menu, "s1", 1) }
        runCurrent()
        a.undo.answer(true)
        assertEquals(MenuOutcome.Undone, job.await())
        assertTrue(commands.calls.isEmpty())
    }

    @Test
    fun menuStaleSigToastsWithoutSending() = runTest {
        val commands = RecordingCommands()
        val toasts = mutableListOf<UiText>()
        assertEquals(MenuOutcome.Stale, MenuAnswerer(commands, { "Mac" }, { toasts += it }).answer("p1", menu, "old", 1))
        assertTrue(commands.calls.isEmpty())
        assertEquals(listOf<UiText>(UiText.Res(R.string.push_menu_stale)), toasts)
    }
}

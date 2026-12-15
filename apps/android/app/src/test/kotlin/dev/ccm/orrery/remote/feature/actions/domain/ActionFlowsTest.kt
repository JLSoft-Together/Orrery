package dev.ccm.orrery.remote.feature.actions.domain

import dev.ccm.orrery.remote.feature.actions.api.MenuOutcome
import dev.ccm.orrery.remote.feature.actions.api.StopOutcome
import dev.ccm.orrery.remote.feature.actions.api.StopTarget
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.RemoteMenuKind
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ActionFlowsTest {
    private fun target(running: Boolean = true) = StopTarget("p1", "Fix", running, 10L)

    private val ok: CommandResult = CommandResult.Ok(buildJsonObject { })

    private suspend fun run(
        t: StopTarget? = target(),
        online: Boolean = true,
        confirmed: Boolean = true,
        log: MutableList<String> = mutableListOf(),
        send: suspend () -> CommandResult = { log += "send"; ok },
    ) = runStopAction(t, { online }, { log += "confirm"; confirmed }, { send() })

    @Test
    fun confirmedSendsOnceAfterConfirm() = runTest {
        val log = mutableListOf<String>()
        assertEquals(StopOutcome.Sent, run(log = log).outcome)
        assertEquals(listOf("confirm", "send"), log)
    }

    @Test
    fun cancelledSendsNothing() = runTest {
        val log = mutableListOf<String>()
        assertEquals(StopOutcome.Cancelled, run(confirmed = false, log = log).outcome)
        assertEquals(listOf("confirm"), log)
    }

    @Test
    fun offlineNeverAsksAndNeverSends() = runTest {
        val log = mutableListOf<String>()
        assertEquals(StopOutcome.Offline, run(online = false, log = log).outcome)
        assertTrue(log.isEmpty())
    }

    @Test
    fun connectionLostWhileDialogOpenDoesNotSend() = runTest {
        val log = mutableListOf<String>()
        var online = true
        val r = runStopAction(target(), { online }, { online = false; true }, { log += "send"; ok })
        assertEquals(StopOutcome.Offline, r.outcome)
        assertTrue(log.isEmpty())
    }

    @Test
    fun paneNotRunningIsRefusedBeforeAsking() = runTest {
        val log = mutableListOf<String>()
        assertEquals(StopOutcome.NotRunning, run(target(running = false), log = log).outcome)
        assertEquals(StopOutcome.NotRunning, run(null, log = log).outcome)
        assertTrue(log.isEmpty())
    }

    @Test
    fun sendErrorIsReportedWithTheError() = runTest {
        val busy = CommandError("busy", null, null)
        val r = run(send = { CommandResult.Failed(busy) })
        assertEquals(StopOutcome.Failed, r.outcome)
        assertEquals(busy, r.error)
        assertEquals("internal", run(send = { error("x") }).error!!.code)
    }

    private val menu = RemoteMenu(
        sig = "s1",
        kind = RemoteMenuKind.Permission,
        question = "Run?",
        items = listOf(RemoteMenuItem(1, "Yes"), RemoteMenuItem(2, "No"), RemoteMenuItem(3, "Other", other = true)),
    )

    private suspend fun menuRun(
        sig: String = "s1",
        index: Int = 1,
        undone: Boolean = false,
        proceed: Boolean = true,
        log: MutableList<String> = mutableListOf(),
        result: CommandResult = ok,
    ) = runMenuAction(menu, sig, index, { log += "undo:${it.label}"; undone }, { proceed }) { s, i -> log += "send:$s:$i"; result }

    @Test
    fun menuSendsAfterUndoWindow() = runTest {
        val log = mutableListOf<String>()
        assertEquals(MenuOutcome.Sent, menuRun(log = log))
        assertEquals(listOf("undo:Yes", "send:s1:1"), log)
    }

    @Test
    fun menuUndoAndSkipSendNothing() = runTest {
        val log = mutableListOf<String>()
        assertEquals(MenuOutcome.Undone, menuRun(undone = true, log = log))
        assertEquals(MenuOutcome.Skipped, menuRun(proceed = false, log = log))
        assertTrue(log.none { it.startsWith("send") })
    }

    @Test
    fun menuStaleWhenSigChangedOrItemIsOther() = runTest {
        val log = mutableListOf<String>()
        assertEquals(MenuOutcome.Stale, menuRun(sig = "s0", log = log))
        assertEquals(MenuOutcome.Stale, menuRun(index = 3, log = log))
        assertTrue(log.isEmpty())
    }

    @Test
    fun menuServerStaleOrBusyMapsToStaleOtherErrorsFail() = runTest {
        assertEquals(MenuOutcome.Stale, menuRun(result = CommandResult.Failed(CommandError("busy", null, null))))
        assertEquals(MenuOutcome.Stale, menuRun(result = CommandResult.Failed(CommandError("stale", null, null))))
        val denied = CommandError("denied", "role", null)
        assertEquals(MenuOutcome.Failed(denied), menuRun(result = CommandResult.Failed(denied)))
    }
}

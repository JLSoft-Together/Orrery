package dev.ccm.orrery.remote.remote.command

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class CommandTest {
    private val ready = LinkState(LinkStatus.Ready, LinkRoute.Relay)
    private val down = LinkState(LinkStatus.Reconnecting, reason = LinkReason.DesktopAbsent)

    @Test
    fun connFailureTiers() {
        assertEquals(ConnFailureKind.PeerSilent, connFailure(ready, "offline")!!.kind)
        assertEquals(ConnFailureKind.PhoneOffline, connFailure(LinkState(LinkStatus.Offline, reason = LinkReason.NetworkLost), "offline")!!.kind)
        assertEquals(ConnFailureKind.Unreachable, connFailure(LinkState(LinkStatus.Offline), "offline")!!.kind)
        assertEquals(ConnFailure(ConnFailureKind.LinkDown, LinkReason.DesktopAbsent), connFailure(down, "offline"))
        assertNull(connFailure(down, "busy"))
    }

    @Test
    fun retryOnlyWhenNotSilent() {
        assertFalse(connFailure(ready, "offline")!!.retryable)
        assertTrue(connFailure(down, "offline")!!.retryable)
        assertFalse(CommandError("busy", null, null).retryable)
    }

    @Test
    fun messagesUseMachineNameForConnectionFailures() {
        val error = CommandError("offline", null, connFailure(down, "offline"))
        val msg = commandMessage(error, "Mac mini") as UiText.Res
        assertEquals(R.string.conn_link_down, msg.id)
        assertEquals("Mac mini", msg.args[0])
        assertEquals(UiText.Res(R.string.reason_desktop_absent), msg.args[1])
    }

    @Test
    fun messagesFallBackToErrorText() {
        val error = CommandError("offline", null, connFailure(down, "offline"))
        assertEquals(UiText.Res(R.string.err_offline), commandMessage(error, null))
        assertEquals(UiText.Res(R.string.err_busy), commandMessage(CommandError("busy", null, null), "Mac"))
        assertEquals(UiText.Res(R.string.err_internal), commandMessage(CommandError("weird", null, null), "Mac"))
        assertEquals(UiText.Res(R.string.err_role_denied), commandMessage(CommandError("denied", "role", null), "Mac"))
    }

    @Test
    fun sessionCommandsMapOutcomes() = runTest {
        val ok = SessionCommands({ _, _, _ -> buildJsonObject { put("x", JsonPrimitive(1)) } }, { ready })
        assertTrue(ok.run("ws.get") is CommandResult.Ok)
        val busy = SessionCommands({ _, _, _ -> throw RemoteCommandException("busy") }, { ready })
        assertEquals("busy", (busy.run("a") as CommandResult.Failed).error.code)
        val offline = SessionCommands({ _, _, _ -> throw RemoteCommandException("offline") }, { down })
        assertEquals(ConnFailureKind.LinkDown, (offline.run("a") as CommandResult.Failed).error.failure!!.kind)
        val crash = SessionCommands({ _, _, _ -> error("x") }, { ready })
        assertEquals("internal", (crash.run("a") as CommandResult.Failed).error.code)
    }

    private class Fake(var next: () -> JsonObject) : MachineCommands {
        val calls = mutableListOf<String>()
        override val link = LinkState(LinkStatus.Reconnecting, reason = LinkReason.DesktopAbsent)
        override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult {
            calls += type
            return try {
                CommandResult.Ok(next())
            } catch (e: RemoteCommandException) {
                CommandResult.Failed(CommandError(e.code, e.detail, connFailure(link, e.code)))
            }
        }
    }

    private fun TestScope.runner(fake: Fake, role: DeviceRole = DeviceRole.Full) =
        CommandRunner(this, fake, { "Mac" }, { role })

    @Test
    fun runnerToastsSuccessAndOffersRetryOnConnectionFailure() = runTest {
        val fake = Fake { throw RemoteCommandException("offline") }
        val runner = runner(fake)
        val got = mutableListOf<ToastMessage>()
        val job = launch(kotlinx.coroutines.Dispatchers.Unconfined) { runner.toasts.collect { got += it } }
        assertNull(runner.run("ws.reopen"))
        assertEquals(1, got.size)
        assertTrue(got[0].retry != null)
        fake.next = { buildJsonObject { } }
        got[0].retry!!.invoke()
        testScheduler.advanceUntilIdle()
        assertEquals(listOf("ws.reopen", "ws.reopen"), fake.calls)
        job.cancel()
    }

    @Test
    fun runnerRequireFullToastsForViewRole() = runTest {
        val runner = runner(Fake { buildJsonObject { } }, DeviceRole.View)
        val got = mutableListOf<ToastMessage>()
        val job = launch(kotlinx.coroutines.Dispatchers.Unconfined) { runner.toasts.collect { got += it } }
        assertFalse(runner.requireFull())
        assertEquals(UiText.Res(R.string.role_need_full), got.single().text)
        job.cancel()
    }
}

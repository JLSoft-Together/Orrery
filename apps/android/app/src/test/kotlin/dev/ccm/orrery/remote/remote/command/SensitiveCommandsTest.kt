package dev.ccm.orrery.remote.remote.command

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class SensitiveCommandsTest {
    private val ready = LinkState(LinkStatus.Ready, LinkRoute.Lan)

    private class Recorder(private val fail: RemoteCommandException? = null) : RequestSender {
        val sent = mutableListOf<Pair<String, JsonObject?>>()
        override suspend fun send(type: String, fields: JsonObject?, timeoutMillis: Long?): JsonObject {
            sent += type to fields
            fail?.let { throw it }
            return buildJsonObject { put("ok", JsonPrimitive(true)) }
        }
    }

    @Test
    fun keysPayloadMatchesFlutter() = runTest {
        val rec = Recorder()
        val commands = SessionCommands(rec) { ready }
        assertTrue(commands.sendKeys("p1", STOP_KEYS, 1234L) is CommandResult.Ok)
        commands.sendKeys("p2", "approve", null)
        assertEquals("ws.keys", rec.sent[0].first)
        assertEquals(
            buildJsonObject {
                put("paneKey", JsonPrimitive("p1"))
                put("keys", JsonPrimitive("stop"))
                put("since", JsonPrimitive(1234L))
            },
            rec.sent[0].second,
        )
        assertEquals(JsonPrimitive(0L), rec.sent[1].second!!["since"])
    }

    @Test
    fun menuPayloadMatchesFlutter() = runTest {
        val rec = Recorder()
        SessionCommands(rec) { ready }.sendMenuChoice("p1", "sig-1", 2)
        assertEquals("ws.menu", rec.sent.single().first)
        assertEquals(
            buildJsonObject {
                put("paneKey", JsonPrimitive("p1"))
                put("sig", JsonPrimitive("sig-1"))
                put("index", JsonPrimitive(2))
            },
            rec.sent.single().second,
        )
    }

    @Test
    fun roleDeniedFromServerMapsToRoleToast() = runTest {
        val commands = SessionCommands(Recorder(RemoteCommandException("denied", "role"))) { ready }
        val failed = commands.sendMenuChoice("p1", "s", 1) as CommandResult.Failed
        assertTrue(failed.error.roleDenied)
        assertEquals(UiText.Res(R.string.err_role_denied), commandMessage(failed.error, "Mac"))
        val plain = SessionCommands(Recorder(RemoteCommandException("denied"))) { ready }.sendKeys("p", "esc", 0) as CommandResult.Failed
        assertEquals(UiText.Res(R.string.err_denied), commandMessage(plain.error, "Mac"))
    }

    @Test
    fun gateFollowsRoleAndCaps() {
        assertEquals(GateVerdict.Allowed, checkGate(DeviceRole.Full, RoleNeed.Full))
        assertEquals(GateVerdict.Allowed, checkGate(DeviceRole.Chat, RoleNeed.Chat))
        assertEquals(GateVerdict.Denied(RoleNeed.Full), checkGate(DeviceRole.Chat, RoleNeed.Full))
        assertEquals(GateVerdict.Denied(RoleNeed.Chat), checkGate(DeviceRole.View, RoleNeed.Chat))
        assertEquals(GateVerdict.MissingCap("qadev"), checkGate(DeviceRole.Full, RoleNeed.Full, "qadev") { false })
        assertEquals(GateVerdict.Denied(RoleNeed.Full), checkGate(DeviceRole.View, RoleNeed.Full, "qadev") { false })
        assertNull(gateMessage(GateVerdict.Allowed))
        assertEquals(UiText.Res(R.string.role_no_chat), gateMessage(GateVerdict.Denied(RoleNeed.Chat)))
        assertEquals(UiText.Res(R.string.role_need_full), gateMessage(GateVerdict.Denied(RoleNeed.Full)))
    }

    @Test
    fun answerKeysNeedChatOthersNeedFull() {
        for (k in listOf("approve", "deny", "stop", "esc", "1", "9")) assertEquals(k, RoleNeed.Chat, keysNeed(k))
        for (k in listOf("0", "10", "ctrl-c", "")) assertEquals(k, RoleNeed.Full, keysNeed(k))
    }

    @Test
    fun runnerRequireChatAndFullToast() = runTest {
        var role = DeviceRole.View
        val runner = CommandRunner(backgroundScope, SessionCommands(Recorder()) { ready }, { "Mac" }, { role })
        val toasts = mutableListOf<UiText>()
        runner.toasts.onEach { toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        assertFalse(runner.requireChat())
        assertFalse(runner.requireFull())
        role = DeviceRole.Chat
        assertTrue(runner.requireChat())
        assertFalse(runner.requireFull())
        role = DeviceRole.Full
        assertTrue(runner.requireChat() && runner.requireFull())
        runCurrent()
        assertEquals(
            listOf(UiText.Res(R.string.role_no_chat), UiText.Res(R.string.role_need_full), UiText.Res(R.string.role_need_full)),
            toasts,
        )
    }
}

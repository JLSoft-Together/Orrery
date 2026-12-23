package dev.ccm.orrery.remote.feature.chat.ui

import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.chat.data.ChatLogCache
import dev.ccm.orrery.remote.feature.chat.data.FakeChatSource
import dev.ccm.orrery.remote.feature.chat.domain.OutboxState
import dev.ccm.orrery.remote.feature.chat.domain.menuJson
import dev.ccm.orrery.remote.feature.chat.domain.page
import dev.ccm.orrery.remote.feature.chat.domain.paneJson
import dev.ccm.orrery.remote.feature.chat.domain.tabJson
import dev.ccm.orrery.remote.feature.chat.domain.workspaceJson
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
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ChatViewModelSendTest {
    private val source = FakeChatSource()

    @After
    fun tearDown() = Dispatchers.resetMain()

    private fun sends() = source.commandsFake.calls.filter { it.first == "ws.send" }

    private fun menus() = source.commandsFake.calls.filter { it.first == "ws.menu" || it.first == "ws.keys" }

    private fun setup(role: String = "full", rules: List<String> = emptyList(), rail: String = "idle", menu: Boolean = false) {
        val hello = buildJsonObject {
            put("role", role)
            put("chat", 1)
            put("dangerRules", JsonArray(rules.map { JsonPrimitive(it) }))
        }
        val pane = paneJson("a", title = "Refactor auth", rail = rail, menu = if (menu) menuJson() else null)
        source.feed.value = feedOf(chatViewOf(workspace = workspaceJson(listOf(tabJson("t1", listOf(pane), project = "/w/alpha"))), hello = hello))
        source.commandsFake.responder = { type, _ ->
            when (type) {
                "chat.watch" -> CommandResult.Ok(page(emptyList(), paneKey = "a"))
                else -> CommandResult.Ok(buildJsonObject { })
            }
        }
    }

    private class Probe(val vm: ChatViewModel) {
        val toasts = mutableListOf<UiText>()
    }

    private fun TestScope.probe(): Probe {
        val dispatcher = StandardTestDispatcher(testScheduler)
        Dispatchers.setMain(dispatcher)
        val vm = ChatViewModel("m", "a", source, ChatLogCache(), backgroundScope, { "x" }, dispatcher, sentTtlMillis = 20_000, undoMillis = 3_000)
        val probe = Probe(vm)
        vm.ui.launchIn(backgroundScope)
        vm.runner.toasts.onEach { probe.toasts += it.text }.launchIn(backgroundScope)
        runCurrent()
        return probe
    }

    @Test
    fun submitSendsTrimmedTextAndCallsAccepted() = runTest {
        setup()
        val p = probe()
        var accepted = false
        p.vm.submit("  run tests ") { accepted = true }
        runCurrent()
        assertTrue(accepted)
        val (_, fields) = sends().single()
        assertEquals(JsonPrimitive("run tests"), fields!!["text"])
        assertEquals(JsonPrimitive("a"), fields["paneKey"])
        assertNull(fields["authed"])
    }

    @Test
    fun offlineSendIsKeptAsUnsentNotLost() = runTest {
        setup()
        val p = probe()
        source.commandsFake.failWith("offline")
        p.vm.submit("hi")
        runCurrent()
        assertEquals(OutboxState.Unsent, p.vm.outbox.value.single().state)
        source.commandsFake.responder = { _, _ -> CommandResult.Ok(buildJsonObject { }) }
        p.vm.resend(p.vm.outbox.value.single().id)
        runCurrent()
        assertEquals(OutboxState.Sent, p.vm.outbox.value.single().state)
    }

    @Test
    fun viewRoleCannotSend() = runTest {
        setup(role = "view")
        val p = probe()
        p.vm.submit("hi")
        runCurrent()
        assertTrue(sends().isEmpty())
        assertEquals(1, p.toasts.size)
    }

    @Test
    fun chatRoleCannotSendBangLine() = runTest {
        setup(role = "chat")
        val p = probe()
        p.vm.submit("!ls")
        runCurrent()
        assertTrue(sends().isEmpty())
        assertEquals(1, p.toasts.size)
        p.vm.submit("hello")
        runCurrent()
        assertEquals(1, sends().size)
    }

    @Test
    fun dangerCancelKeepsTextAndSendsNothing() = runTest {
        setup(rules = listOf("rm -rf"))
        val p = probe()
        var accepted = false
        p.vm.submit("rm -rf build") { accepted = true }
        runCurrent()
        assertNotNull(p.vm.danger.prompt.request.value)
        assertTrue(sends().isEmpty())
        p.vm.danger.prompt.answer(false)
        runCurrent()
        assertFalse(accepted)
        assertTrue(sends().isEmpty())
        assertTrue(p.vm.outbox.value.isEmpty())
    }

    @Test
    fun dangerConfirmSendsWithAuthedFlag() = runTest {
        setup(rules = listOf("rm -rf"))
        val p = probe()
        p.vm.submit("rm -rf build")
        runCurrent()
        p.vm.danger.prompt.answer(true)
        runCurrent()
        assertEquals(JsonPrimitive(true), sends().single().second!!["authed"])
    }

    @Test
    fun safeTextNeverAsks() = runTest {
        setup(rules = listOf("rm -rf"))
        val p = probe()
        p.vm.submit("ls")
        runCurrent()
        assertNull(p.vm.danger.prompt.request.value)
        assertEquals(1, sends().size)
    }

    @Test
    fun needsAuthFromServerAsksOnceAndRetries() = runTest {
        setup()
        val p = probe()
        var first = true
        source.commandsFake.responder = { type, _ ->
            if (type == "ws.send" && first) {
                first = false
                CommandResult.Failed(dev.ccm.orrery.remote.remote.command.CommandError("needsAuth", null, null))
            } else {
                CommandResult.Ok(buildJsonObject { })
            }
        }
        p.vm.submit("deploy")
        runCurrent()
        assertNotNull(p.vm.danger.prompt.request.value)
        p.vm.danger.prompt.answer(true)
        runCurrent()
        assertEquals(2, sends().size)
        assertEquals(JsonPrimitive(true), sends().last().second!!["authed"])
    }

    @Test
    fun askedPaneWithMenuSendsNothingWithoutATap() = runTest {
        setup(rail = "asked", menu = true)
        val p = probe()
        advanceTimeBy(60_000)
        runCurrent()
        assertEquals("abcd", p.vm.ui.value.pane?.menu?.sig)
        source.feed.value = source.feed.value.let { it.copy(view = it.view.copy(revision = it.view.revision + 1)) }
        advanceTimeBy(60_000)
        runCurrent()
        assertTrue(menus().isEmpty())
        assertTrue(sends().isEmpty())
    }

    @Test
    fun menuTapWaitsForUndoWindowThenSendsOnce() = runTest {
        setup(rail = "asked", menu = true)
        val p = probe()
        val item = p.vm.ui.value.pane!!.menu!!.items[1]
        p.vm.answer(item)
        runCurrent()
        assertTrue(menus().isEmpty())
        advanceTimeBy(2_000)
        runCurrent()
        assertTrue(menus().isEmpty())
        advanceTimeBy(1_500)
        runCurrent()
        val (type, fields) = menus().single()
        assertEquals("ws.menu", type)
        assertEquals(JsonPrimitive("abcd"), fields!!["sig"])
        assertEquals(JsonPrimitive(2), fields["index"])
        assertEquals("No", p.vm.sent.value?.label)
    }

    @Test
    fun menuUndoSendsNothing() = runTest {
        setup(rail = "asked", menu = true)
        val p = probe()
        p.vm.answer(p.vm.ui.value.pane!!.menu!!.items[0])
        runCurrent()
        p.vm.answerer.undo.answer(true)
        advanceTimeBy(5_000)
        runCurrent()
        assertTrue(menus().isEmpty())
    }

    @Test
    fun secondTapWhileWaitingIsIgnored() = runTest {
        setup(rail = "asked", menu = true)
        val p = probe()
        val items = p.vm.ui.value.pane!!.menu!!.items
        p.vm.answer(items[0])
        runCurrent()
        p.vm.answer(items[1])
        advanceTimeBy(4_000)
        runCurrent()
        assertEquals(1, menus().size)
        assertEquals(JsonPrimitive(1), menus().single().second!!["index"])
    }

    @Test
    fun stopAsksThenSendsKeys() = runTest {
        setup(rail = "working")
        val p = probe()
        p.vm.stop()
        runCurrent()
        assertNotNull(p.vm.stopper.prompt.request.value)
        assertTrue(menus().isEmpty())
        p.vm.stopper.prompt.answer(true)
        runCurrent()
        val (type, fields) = menus().single()
        assertEquals("ws.keys", type)
        assertEquals(JsonPrimitive("stop"), fields!!["keys"])
    }

    @Test
    fun openingAParkedPaneWakesItOnceAndViewOnlyDoesNot() = runTest {
        setup(rail = "parked")
        probe()
        runCurrent()
        assertEquals(1, source.commandsFake.types().count { it == "ws.wake" })
        source.commandsFake.calls.clear()
        setup(role = "view", rail = "parked")
        probe()
        runCurrent()
        assertEquals(0, source.commandsFake.types().count { it == "ws.wake" })
    }
}

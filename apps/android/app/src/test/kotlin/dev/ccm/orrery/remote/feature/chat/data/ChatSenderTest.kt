package dev.ccm.orrery.remote.feature.chat.data

import dev.ccm.orrery.remote.feature.chat.domain.ChatItem
import dev.ccm.orrery.remote.feature.chat.domain.ChatLog
import dev.ccm.orrery.remote.feature.chat.domain.OutboxState
import dev.ccm.orrery.remote.feature.chat.domain.ai
import dev.ccm.orrery.remote.feature.chat.domain.me
import dev.ccm.orrery.remote.feature.chat.domain.page
import dev.ccm.orrery.remote.feature.chat.domain.pageOf
import dev.ccm.orrery.remote.remote.command.CommandError
import dev.ccm.orrery.remote.remote.command.CommandResult
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ChatSenderTest {
    private val commands = FakeChatCommands()
    private var items: List<ChatItem> = ChatLog("a").addPage(pageOf(page(listOf(me("u1", 10, "hi"), ai("a1", 20, "hello"))))).items

    private fun TestScope.sender(reauthorize: (suspend (String) -> Boolean)? = null) =
        ChatSender("a", commands, backgroundScope, { items }, reauthorize, sentTtlMillis = 20_000)

    private fun echo(text: String): List<ChatItem> =
        ChatLog("a").addPage(pageOf(page(listOf(me("u1", 10, "hi"), ai("a1", 20, "hello"), me("u2", 40, text))))).items

    @Test
    fun sendTrimsShowsAtOnceAndPostsExactPayload() = runTest {
        val s = sender()
        assertTrue(s.send("  run tests  "))
        val item = s.outbox.value.single()
        assertEquals("run tests", item.text)
        assertEquals(OutboxState.Sent, item.state)
        val (type, fields) = commands.calls.single()
        assertEquals("ws.send", type)
        assertEquals(buildJsonObject { put("paneKey", JsonPrimitive("a")); put("text", JsonPrimitive("run tests")) }, fields)
    }

    @Test
    fun emptyTextIsNotSent() = runTest {
        val s = sender()
        assertFalse(s.send("   "))
        assertTrue(commands.calls.isEmpty())
        assertTrue(s.outbox.value.isEmpty())
    }

    @Test
    fun sentItemLeavesWhenTheEchoArrives() = runTest {
        val s = sender()
        s.send("run tests")
        s.reconcile(items)
        assertEquals(1, s.outbox.value.size)
        s.reconcile(echo("run tests"))
        assertTrue(s.outbox.value.isEmpty())
    }

    @Test
    fun oldIdenticalMessageIsNotTakenAsTheEcho() = runTest {
        val s = sender()
        s.send("hi")
        s.reconcile(items)
        assertEquals(1, s.outbox.value.size)
    }

    @Test
    fun sentItemExpiresAfterTtl() = runTest {
        val s = sender()
        s.send("x")
        advanceTimeBy(19_000)
        runCurrent()
        assertEquals(1, s.outbox.value.size)
        advanceTimeBy(2_000)
        runCurrent()
        assertTrue(s.outbox.value.isEmpty())
    }

    @Test
    fun failedSendIsKeptUnsentAndResendWorks() = runTest {
        val s = sender()
        commands.failWith("offline")
        assertFalse(s.send("hi"))
        val failed = s.outbox.value.single()
        assertEquals(OutboxState.Unsent, failed.state)
        assertEquals("offline", failed.error)
        commands.responder = { _, _ -> CommandResult.Ok(buildJsonObject { }) }
        assertTrue(s.resend(failed.id))
        assertEquals(OutboxState.Sent, s.outbox.value.single().state)
        assertEquals(2, commands.calls.size)
    }

    @Test
    fun authedFlagIsSentWhenGiven() = runTest {
        val s = sender()
        s.send("rm -rf x", authed = true)
        assertEquals(JsonPrimitive(true), commands.calls.single().second!!["authed"])
    }

    @Test
    fun needsAuthAsksOnceThenRetriesWithAuthed() = runTest {
        var asked = 0
        val s = sender { asked++; true }
        var first = true
        commands.responder = { _, fields ->
            if (first) {
                first = false
                CommandResult.Failed(CommandError("needsAuth", null, null))
            } else {
                assertEquals(JsonPrimitive(true), fields!!["authed"])
                CommandResult.Ok(buildJsonObject { })
            }
        }
        assertTrue(s.send("rm -rf x"))
        assertEquals(1, asked)
        assertEquals(2, commands.calls.size)
    }

    @Test
    fun needsAuthTwiceStopsAfterOneRetry() = runTest {
        var asked = 0
        val s = sender { asked++; true }
        commands.failWith("needsAuth")
        assertFalse(s.send("rm -rf x"))
        assertEquals(1, asked)
        assertEquals(2, commands.calls.size)
        assertEquals(OutboxState.Unsent, s.outbox.value.single().state)
    }

    @Test
    fun needsAuthDeclinedLeavesItUnsent() = runTest {
        val s = sender { false }
        commands.failWith("needsAuth")
        assertFalse(s.send("rm -rf x"))
        assertEquals(1, commands.calls.size)
        assertEquals("needsAuth", s.outbox.value.single().error)
    }

    @Test
    fun discardRemovesAndCancelsTimer() = runTest {
        val s = sender()
        s.send("x")
        s.discard(s.outbox.value.single().id)
        assertTrue(s.outbox.value.isEmpty())
    }
}

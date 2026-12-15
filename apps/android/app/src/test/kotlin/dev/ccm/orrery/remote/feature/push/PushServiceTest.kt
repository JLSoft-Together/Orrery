package dev.ccm.orrery.remote.feature.push

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.feature.push.domain.PUSH_ENABLED_KEY
import dev.ccm.orrery.remote.feature.push.domain.PUSH_PENDING_KEY
import dev.ccm.orrery.remote.feature.push.domain.PUSH_SEAL_OK_KEY
import dev.ccm.orrery.remote.feature.push.domain.PushArrival
import dev.ccm.orrery.remote.feature.push.domain.PushConfig
import dev.ccm.orrery.remote.feature.push.domain.PushConfigUpdate
import dev.ccm.orrery.remote.feature.push.domain.PushKeys
import dev.ccm.orrery.remote.feature.push.domain.PushResult
import dev.ccm.orrery.remote.feature.push.domain.SealOpener
import dev.ccm.orrery.remote.feature.push.engine.PUSH_PAUSE_MILLIS
import dev.ccm.orrery.remote.feature.push.engine.PushInbox
import dev.ccm.orrery.remote.feature.push.engine.PushService
import dev.ccm.orrery.remote.feature.push.engine.WaitingSink
import dev.ccm.orrery.remote.feature.push.engine.readPushedWaiting
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class PushServiceTest {
    private fun TestScope.service(gateway: FakeGateway, kv: MemorySecureKv, host: FakeHost): PushService =
        PushService(gateway, kv, host, backgroundScope, { testScheduler.currentTime }, { "vi" }, serial = StandardTestDispatcher(testScheduler))

    @Test
    fun configThenSessionRegistersWithSealAndLocale() = runTest {
        val gateway = FakeGateway()
        val kv = MemorySecureKv()
        val host = FakeHost()
        val s = service(gateway, kv, host)
        s.init()
        runCurrent()
        host.updates.emit(PushConfigUpdate("m1", sampleConfig))
        val session = FakeSession("m1")
        host.ready.emit(session)
        runCurrent()
        assertTrue(s.state.value.configured)
        assertEquals(PushResult.On, s.setEnabled(true, "m1"))
        runCurrent()
        val (type, fields) = session.sent.last()
        assertEquals("push.register", type)
        assertEquals("tok1", fields["token"]!!.jsonPrimitive.content)
        assertEquals("vi", fields["locale"]!!.jsonPrimitive.content)
        assertEquals("2", fields["seal"]!!.jsonPrimitive.content)
        assertEquals("false", fields["sealOk"]!!.jsonPrimitive.content)
        assertEquals(listOf("error"), (fields["mute"] as JsonArray).map { it.jsonPrimitive.content })
        assertEquals("on", kv.data[PUSH_ENABLED_KEY])
    }

    @Test
    fun deniedPermissionKeepsOff() = runTest {
        val host = FakeHost()
        val s = service(FakeGateway(granted = false), MemorySecureKv(), host)
        s.init()
        host.updates.emit(PushConfigUpdate("m1", sampleConfig))
        runCurrent()
        assertEquals(PushResult.Denied, s.setEnabled(true))
        assertFalse(s.state.value.enabled)
    }

    @Test
    fun noConfigIsUnavailableAndForeignProjectIsSkipped() = runTest {
        val gateway = FakeGateway()
        val host = FakeHost()
        val s = service(gateway, MemorySecureKv(), host)
        s.init()
        assertEquals(PushResult.Unavailable, s.setEnabled(true))
        host.updates.emit(PushConfigUpdate("m1", sampleConfig))
        host.updates.emit(PushConfigUpdate("m2", PushConfig("k", "1:2:android:3", "9", "other-proj")))
        val other = FakeSession("m2")
        host.ready.emit(other)
        runCurrent()
        assertEquals(PushResult.On, s.setEnabled(true, "m1"))
        runCurrent()
        assertTrue(other.sent.isEmpty())
        assertEquals(1, s.state.value.foreign)
    }

    @Test
    fun turningOffUnregistersAndQueuesOfflineMachines() = runTest {
        val gateway = FakeGateway()
        val kv = MemorySecureKv()
        val host = FakeHost()
        val s = service(gateway, kv, host)
        s.init()
        host.updates.emit(PushConfigUpdate("m1", sampleConfig))
        host.updates.emit(PushConfigUpdate("m2", sampleConfig))
        val online = FakeSession("m1")
        host.ready.emit(online)
        runCurrent()
        s.setEnabled(true)
        assertEquals(PushResult.Off, s.setEnabled(false))
        assertEquals("push.unregister", online.sent.last().first)
        assertEquals("[\"m2\"]", kv.data[PUSH_PENDING_KEY])
        assertEquals(1, gateway.deleted)
        val late = FakeSession("m2")
        host.ready.emit(late)
        runCurrent()
        assertEquals("push.unregister", late.sent.single().first)
        assertEquals("[]", kv.data[PUSH_PENDING_KEY])
    }

    @Test
    fun pauseMutesAllGroupsAndEndsAfterAnHour() = runTest {
        val host = FakeHost()
        val s = service(FakeGateway(), MemorySecureKv(), host)
        s.init()
        host.updates.emit(PushConfigUpdate("m1", sampleConfig))
        val session = FakeSession("m1")
        host.ready.emit(session)
        runCurrent()
        s.setEnabled(true)
        s.pauseOneHour()
        runCurrent()
        val paused = session.sent.last().second
        assertEquals(3, (paused["mute"] as JsonArray).size)
        assertTrue(paused.containsKey("pauseUntil"))
        advanceTimeBy(PUSH_PAUSE_MILLIS + 10)
        runCurrent()
        assertNull(s.state.value.pausedUntil)
        assertEquals(1, (session.sent.last().second["mute"] as JsonArray).size)
    }

    @Test
    fun tokenRefreshReregisters() = runTest {
        val gateway = FakeGateway()
        val host = FakeHost()
        val s = service(gateway, MemorySecureKv(), host)
        s.init()
        host.updates.emit(PushConfigUpdate("m1", sampleConfig))
        val session = FakeSession("m1")
        host.ready.emit(session)
        runCurrent()
        s.setEnabled(true)
        gateway.refresh.emit(dev.ccm.orrery.remote.feature.push.domain.PushTokenChange("orrery-demo", "tok2"))
        runCurrent()
        assertEquals("tok2", session.sent.last().second["token"]!!.jsonPrimitive.content)
    }
}

@OptIn(ExperimentalCoroutinesApi::class)
class PushInboxTest {
    private class Sink : WaitingSink {
        var last: Pair<Int, List<String>>? = null
        override suspend fun apply(count: Int, labels: List<String>, at: Long) {
            last = count to labels
        }

        override suspend fun setPausedUntil(until: Long?) = Unit
    }

    private val sealedOpener = SealOpener { _, _, _, _, _ -> """{"t":"Claude","b":"Need you","p":"p1","wl":["Fix bug"]}""".toByteArray() }
    private val keys = PushKeys(own = { ByteArray(32) }, machine = { ByteArray(32) })

    private fun TestScope.inbox(kv: MemorySecureKv, notifier: FakeNotifier, foreground: Boolean = false, open: Boolean = false, sink: WaitingSink = Sink()) =
        PushInbox(kv, keys, sealedOpener, { FakeTexts }, notifier, { 1_000L }, { foreground }, { open }, sink)

    @Test
    fun backgroundSealedPushShowsDecryptedTextAndRecordsWaiting() = runTest {
        val kv = MemorySecureKv()
        val notifier = FakeNotifier()
        val sink = Sink()
        val shown = inbox(kv, notifier, sink = sink).handle(PushArrival(mapOf("m" to "m1", "k" to "question", "e" to "x", "v" to "2", "w" to "1"), shown = false))
        assertEquals("Claude", shown!!.title)
        assertEquals(1 to listOf("Fix bug"), sink.last)
        assertEquals("on", kv.data[PUSH_SEAL_OK_KEY])
        assertEquals(1, readPushedWaiting(kv, 1_000L)["m1"]!!.count)
    }

    @Test
    fun sealedFailureFallsBackToFixedText() = runTest {
        val kv = MemorySecureKv()
        val notifier = FakeNotifier(failSealed = true)
        val shown = inbox(kv, notifier).handle(PushArrival(mapOf("m" to "m1", "k" to "done", "e" to "x", "v" to "2"), shown = false))
        assertEquals("T:done", shown!!.title)
    }

    @Test
    fun foregroundOnOpenSessionIsSilentButForcedKindsShow() = runTest {
        val notifier = FakeNotifier()
        val box = inbox(MemorySecureKv(), notifier, foreground = true, open = true)
        assertNull(box.handle(PushArrival(mapOf("m" to "m1", "k" to "done"), shown = false)))
        assertEquals("T:crash", box.handle(PushArrival(mapOf("m" to "m1", "k" to "crash"), shown = false))!!.title)
    }

    @Test
    fun clearCancelsMachineNotifications() = runTest {
        val notifier = FakeNotifier()
        assertNull(inbox(MemorySecureKv(), notifier).handle(PushArrival(mapOf("m" to "m1", "k" to "clear"), shown = false)))
        assertEquals(listOf("m1"), notifier.cleared)
    }

    @Test
    fun pausedDropsNormalButNotAlerts() = runTest {
        val kv = MemorySecureKv(mapOf("push.pausedUntil" to "5000"))
        val notifier = FakeNotifier()
        val box = inbox(kv, notifier)
        assertNull(box.handle(PushArrival(mapOf("m" to "m1", "k" to "done"), shown = false)))
        assertEquals("clash", box.handle(PushArrival(mapOf("m" to "m1", "k" to "clash"), shown = false))!!.kind)
    }

    @Test
    fun systemShownBackgroundPushIsNotDuplicated() = runTest {
        val notifier = FakeNotifier()
        assertNull(inbox(MemorySecureKv(), notifier).handle(PushArrival(mapOf("m" to "m1", "k" to "done"), shown = true)))
        assertTrue(notifier.shown.isEmpty())
    }
}

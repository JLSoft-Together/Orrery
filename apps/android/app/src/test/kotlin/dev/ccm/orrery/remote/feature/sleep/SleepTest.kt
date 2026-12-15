package dev.ccm.orrery.remote.feature.sleep

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.feature.sleep.domain.NightSummary
import dev.ccm.orrery.remote.feature.sleep.domain.NightTally
import dev.ccm.orrery.remote.feature.sleep.domain.SleepConfig
import dev.ccm.orrery.remote.feature.sleep.domain.WaitingCount
import dev.ccm.orrery.remote.feature.sleep.domain.ZoneOffsets
import dev.ccm.orrery.remote.feature.sleep.domain.inSleep
import dev.ccm.orrery.remote.feature.sleep.domain.isQuietPush
import dev.ccm.orrery.remote.feature.sleep.domain.nightEnd
import dev.ccm.orrery.remote.feature.sleep.domain.nightKey
import dev.ccm.orrery.remote.feature.sleep.domain.summarizeNight
import dev.ccm.orrery.remote.feature.sleep.engine.DigestScheduler
import dev.ccm.orrery.remote.feature.sleep.engine.DigestTexts
import dev.ccm.orrery.remote.feature.sleep.engine.SLEEP_SENT_KEY
import dev.ccm.orrery.remote.feature.sleep.engine.SleepController
import dev.ccm.orrery.remote.feature.sleep.engine.SleepDigest
import dev.ccm.orrery.remote.feature.sleep.engine.readSleepConfig
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

private const val HOUR = 3_600_000L
private const val DAY = 24 * HOUR
private val utc = ZoneOffsets { 0L }
private val on = SleepConfig(enabled = true)

private class FakeScheduler : DigestScheduler {
    var at: Long? = null
    var body: String? = null
    var cancels = 0

    override suspend fun schedule(at: Long, title: String, body: String, payload: String) {
        this.at = at
        this.body = body
    }

    override suspend fun cancel() {
        cancels += 1
        at = null
    }
}

private object Texts : DigestTexts {
    override val title = "Morning digest"

    override fun body(summary: NightSummary) = "d${summary.done} e${summary.error} w${summary.waiting}"
}

class SleepRulesTest {
    @Test
    fun configRoundTripAndBadInput() {
        val c = SleepConfig(true, 60, 480, keepWaiting = true, keepError = false)
        assertEquals(c, SleepConfig.decode(c.encode()))
        assertEquals(SleepConfig(), SleepConfig.decode("garbage"))
        assertEquals(SleepConfig(), SleepConfig.decode(null))
        assertEquals(SleepConfig(enabled = true), SleepConfig.decode("{\"on\":true,\"s\":9999,\"e\":-1}"))
    }

    @Test
    fun inSleepAcrossMidnight() {
        assertTrue(inSleep(on, 23 * HOUR + 30 * 60_000, utc))
        assertTrue(inSleep(on, DAY + 3 * HOUR, utc))
        assertFalse(inSleep(on, DAY + 12 * HOUR, utc))
        assertFalse(inSleep(on.copy(enabled = false), 3 * HOUR, utc))
        assertFalse(inSleep(on.copy(startMin = 60, endMin = 60), 3 * HOUR, utc))
    }

    @Test
    fun nightEndAndKey() {
        val at = 2 * DAY + 23 * HOUR + 30 * 60_000
        val end = nightEnd(on, at, utc)
        assertEquals(3 * DAY + 7 * HOUR, end)
        assertEquals("1970-01-04", nightKey(end, utc))
        assertEquals(2 * DAY + 7 * HOUR, nightEnd(on, 2 * DAY + 3 * HOUR, utc))
    }

    @Test
    fun zoneOffsetShiftsWallClock() {
        val plus7 = ZoneOffsets { 7 * HOUR }
        assertTrue(inSleep(on, 17 * HOUR, plus7))
        assertFalse(inSleep(on, 12 * HOUR, plus7))
    }

    @Test
    fun quietPushRules() {
        val night = 2 * HOUR
        assertTrue(isQuietPush(on, "done", night, utc))
        assertFalse(isQuietPush(on, "security", night, utc))
        assertFalse(isQuietPush(on, "apk", night, utc))
        assertTrue(isQuietPush(on, "permission", night, utc))
        assertFalse(isQuietPush(on.copy(keepWaiting = true), "permission", night, utc))
        assertTrue(isQuietPush(on, "error", night, utc))
        assertFalse(isQuietPush(on.copy(keepError = true), "error", night, utc))
        assertFalse(isQuietPush(on, "done", 12 * HOUR, utc))
    }

    @Test
    fun tallyRoundTripAndSummary() {
        val end = DAY + 7 * HOUR
        val tally = NightTally("1970-01-02", end).add("done").add("done").add("error")
        assertEquals(tally, NightTally.decode(tally.encode()))
        assertNull(NightTally.decode("{\"k\":1}"))
        val waiting = mapOf("m1" to WaitingCount(2, DAY + 1 * HOUR), "m2" to WaitingCount(5, DAY - 20 * HOUR))
        assertEquals(NightSummary(2, 1, 2), summarizeNight(on, end, tally, waiting))
        assertEquals(NightSummary(0, 0, 2), summarizeNight(on, end, tally.copy(end = 1), waiting))
    }
}

class SleepDigestTest {
    private val kv = MemorySecureKv()
    private val scheduler = FakeScheduler()
    private var now = 2 * HOUR
    private var waiting = emptyMap<String, WaitingCount>()
    private val digest = SleepDigest(kv, scheduler, { Texts }, { waiting }, { now }, utc)

    private suspend fun enable() = kv.write("sleep.cfg.v1", on.encode())

    @Test
    fun noteDuringSleepCountsAndSchedules() = runTest {
        enable()
        digest.note("done")
        digest.note("done")
        digest.note("error")
        assertEquals(7 * HOUR, scheduler.at)
        assertEquals("d2 e1 w0", scheduler.body)
    }

    @Test
    fun noteOutsideSleepIsIgnored() = runTest {
        enable()
        now = 12 * HOUR
        digest.note("done")
        assertNull(scheduler.at)
    }

    @Test
    fun waitingOnlyScheduleUsesPushedWaiting() = runTest {
        enable()
        waiting = mapOf("m" to WaitingCount(3, 1 * HOUR))
        digest.refresh()
        assertEquals("d0 e0 w3", scheduler.body)
    }

    @Test
    fun emptyNightCancels() = runTest {
        enable()
        digest.refresh()
        assertNull(scheduler.at)
        assertEquals(1, scheduler.cancels)
    }

    @Test
    fun morningSettlesAndMarksSent() = runTest {
        enable()
        digest.note("done")
        now = 8 * HOUR
        digest.settle()
        assertEquals("1970-01-01", kv.read(SLEEP_SENT_KEY))
        assertNull(digest.pending())
    }

    @Test
    fun clearCancelsAndDropsTally() = runTest {
        enable()
        digest.note("done")
        digest.clear()
        assertNull(scheduler.at)
        assertNull(kv.read("sleep.log.v1"))
    }

    @Test
    fun controllerUpdateWritesAndDisables() = runTest {
        val controller = SleepController(kv, digest)
        controller.update(on)
        assertTrue(readSleepConfig(kv).enabled)
        digest.note("done")
        controller.update(on.copy(enabled = false))
        assertNull(scheduler.at)
        assertFalse(controller.config.value.enabled)
    }
}

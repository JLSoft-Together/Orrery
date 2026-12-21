package dev.ccm.orrery.remote.feature.lock

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.lock.domain.AppLock
import dev.ccm.orrery.remote.feature.lock.domain.DeviceAuth
import dev.ccm.orrery.remote.feature.lock.domain.LOCK_DEFAULT_VERSION
import dev.ccm.orrery.remote.feature.lock.domain.LOCK_DEFAULT_VERSION_KEY
import dev.ccm.orrery.remote.feature.lock.domain.LOCK_ENABLED_KEY
import dev.ccm.orrery.remote.feature.lock.domain.LOCK_TIMEOUT_KEY
import dev.ccm.orrery.remote.feature.lock.domain.LockTimeout
import dev.ccm.orrery.remote.feature.lock.domain.MonotonicClock
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class FakeDeviceAuth(var outcome: AuthOutcome = AuthOutcome.Success, var insecure: Boolean = false) : DeviceAuth {
    var calls = 0
    var gate: CompletableDeferred<Unit>? = null

    override suspend fun authenticate(): AuthOutcome {
        calls++
        gate?.await()
        return outcome
    }

    override suspend fun isDeviceInsecure(): Boolean = insecure
}

@OptIn(ExperimentalCoroutinesApi::class)
class AppLockTest {
    private var wallSkew = 0L
    private var monoSkew = 0L

    private fun TestScope.build(auth: DeviceAuth, kv: MemorySecureKv = MemorySecureKv()): AppLock =
        AppLock(auth, kv, backgroundScope, AppClock { testScheduler.currentTime + wallSkew }, MonotonicClock { testScheduler.currentTime + monoSkew })

    @Test
    fun defaultsToEnabledHourAndLockedAfterLoad() = runTest {
        val lock = build(FakeDeviceAuth())
        assertTrue(lock.state.value.shut)
        lock.load()
        val s = lock.state.value
        assertTrue(s.enabled && s.locked && s.loaded)
        assertEquals(LockTimeout.Hour1, s.timeout)
    }

    @Test
    fun defaultsToDisabledWhenDeviceHasNoScreenLock() = runTest {
        val lock = build(FakeDeviceAuth(insecure = true))
        lock.load()
        val s = lock.state.value
        assertFalse(s.enabled)
        assertFalse(s.shut)
        assertFalse(s.hostLocked)
    }

    @Test
    fun explicitChoiceSurvivesOnInsecureDevice() = runTest {
        val kv = MemorySecureKv(mapOf(LOCK_ENABLED_KEY to "1"))
        val lock = build(FakeDeviceAuth(insecure = true), kv)
        lock.load()
        assertTrue(lock.state.value.enabled)
    }

    @Test
    fun explicitOffSurvivesOnSecureDevice() = runTest {
        val lock = build(FakeDeviceAuth(insecure = false), MemorySecureKv(mapOf(LOCK_ENABLED_KEY to "0")))
        lock.load()
        assertFalse(lock.state.value.enabled)
    }

    @Test
    fun firstLoadPersistsDefaultAndStampsVersion() = runTest {
        val kv = MemorySecureKv()
        build(FakeDeviceAuth(insecure = true), kv).load()
        assertEquals(LOCK_DEFAULT_VERSION, kv.read(LOCK_DEFAULT_VERSION_KEY))
        assertEquals("0", kv.read(LOCK_ENABLED_KEY))
    }

    @Test
    fun defaultIsAppliedOnceEvenIfScreenLockChangesLater() = runTest {
        val kv = MemorySecureKv()
        val auth = FakeDeviceAuth(insecure = false)
        build(auth, kv).load()
        assertEquals("1", kv.read(LOCK_ENABLED_KEY))
        auth.insecure = true
        val second = build(auth, kv)
        second.load()
        assertTrue(second.state.value.enabled)
        assertTrue(second.turnOffWithoutAuth())
        assertFalse(second.state.value.enabled)
        assertEquals("0", kv.read(LOCK_ENABLED_KEY))
    }

    @Test
    fun storedOffMeansUnlockedAndHostNotLocked() = runTest {
        val kv = MemorySecureKv(mapOf(LOCK_ENABLED_KEY to "0", LOCK_TIMEOUT_KEY to "minutes15"))
        val lock = build(FakeDeviceAuth(), kv)
        lock.load()
        assertFalse(lock.state.value.shut)
        assertFalse(lock.state.value.hostLocked)
        assertEquals(LockTimeout.Minutes15, lock.state.value.timeout)
    }

    @Test
    fun flutterTrueValueStillCountsAsEnabled() = runTest {
        val lock = build(FakeDeviceAuth(), MemorySecureKv(mapOf(LOCK_ENABLED_KEY to "true", LOCK_TIMEOUT_KEY to "nonsense")))
        lock.load()
        assertTrue(lock.state.value.enabled)
        assertEquals(LockTimeout.Hour1, lock.state.value.timeout)
    }

    @Test
    fun unlockSuccessOpensAndFailureKeepsLocked() = runTest {
        val auth = FakeDeviceAuth(AuthOutcome.Failed)
        val lock = build(auth)
        lock.load()
        assertEquals(AuthOutcome.Failed, lock.unlock())
        assertTrue(lock.state.value.locked)
        assertEquals(AuthOutcome.Failed, lock.state.value.last)
        auth.outcome = AuthOutcome.Success
        assertEquals(AuthOutcome.Success, lock.unlock())
        assertFalse(lock.state.value.locked)
    }

    @Test
    fun concurrentAsksShareOnePrompt() = runTest {
        val auth = FakeDeviceAuth()
        auth.gate = CompletableDeferred()
        val lock = build(auth)
        lock.load()
        val a = backgroundScope.launch { lock.unlock() }
        val b = backgroundScope.launch { lock.confirm() }
        runCurrent()
        assertTrue(lock.state.value.busy)
        auth.gate!!.complete(Unit)
        runCurrent()
        a.join()
        b.join()
        assertEquals(1, auth.calls)
        assertFalse(lock.state.value.busy)
        assertFalse(lock.state.value.locked)
    }

    @Test
    fun timeoutLocksAfterSpan() = runTest {
        val lock = build(FakeDeviceAuth())
        lock.load()
        lock.unlock()
        advanceTimeBy(LockTimeout.Hour1.millis - 1)
        runCurrent()
        assertFalse(lock.state.value.locked)
        advanceTimeBy(2)
        runCurrent()
        assertTrue(lock.state.value.locked)
    }

    @Test
    fun monotonicJumpCountsEvenWhenWallClockIsTurnedBack() = runTest {
        val auth = FakeDeviceAuth()
        val lock = build(auth)
        lock.load()
        lock.unlock()
        auth.outcome = AuthOutcome.Cancelled
        wallSkew = -10 * 60 * 60_000L
        monoSkew = LockTimeout.Hour1.millis
        assertTrue(lock.expired)
        lock.appPaused()
        lock.appResumed()
        runCurrent()
        assertTrue(lock.state.value.locked)
    }

    @Test
    fun everyOpenLocksOnPauseAndAsksOnResume() = runTest {
        val auth = FakeDeviceAuth()
        val kv = MemorySecureKv(mapOf(LOCK_TIMEOUT_KEY to "everyOpen"))
        val lock = build(auth, kv)
        lock.load()
        lock.unlock()
        assertEquals(1, auth.calls)
        lock.appPaused()
        assertTrue(lock.state.value.locked)
        lock.appResumed()
        runCurrent()
        assertEquals(2, auth.calls)
        assertFalse(lock.state.value.locked)
    }

    @Test
    fun pauseDuringPromptDoesNotLockUnlessEveryOpen() = runTest {
        val auth = FakeDeviceAuth()
        auth.gate = CompletableDeferred()
        val lock = build(auth)
        lock.load()
        val job = backgroundScope.launch { lock.unlock() }
        runCurrent()
        lock.appPaused()
        lock.appResumed()
        auth.gate!!.complete(Unit)
        job.join()
        assertFalse(lock.state.value.locked)
    }

    @Test
    fun turnOffWithoutAuthOnlyOnInsecureDevice() = runTest {
        val auth = FakeDeviceAuth(AuthOutcome.NotAvailable, insecure = false)
        val kv = MemorySecureKv()
        val lock = build(auth, kv)
        lock.load()
        assertFalse(lock.turnOffWithoutAuth())
        auth.insecure = true
        assertTrue(lock.turnOffWithoutAuth())
        assertFalse(lock.state.value.shut)
        assertEquals("0", kv.data[LOCK_ENABLED_KEY])
    }

    @Test
    fun applyPersistsAndRearmsWhenUnlocked() = runTest {
        val kv = MemorySecureKv()
        val lock = build(FakeDeviceAuth(), kv)
        lock.load()
        lock.unlock()
        assertTrue(lock.apply(timeout = LockTimeout.Minutes15))
        assertEquals("minutes15", kv.data[LOCK_TIMEOUT_KEY])
        assertEquals("1", kv.data[LOCK_ENABLED_KEY])
        advanceTimeBy(LockTimeout.Minutes15.millis + 1)
        runCurrent()
        assertTrue(lock.state.value.locked)
    }

    @Test
    fun lockIfExpiredOnlyActsAfterTimeout() = runTest {
        val lock = build(FakeDeviceAuth())
        lock.load()
        lock.unlock()
        lock.lockIfExpired()
        assertFalse(lock.state.value.locked)
        monoSkew = LockTimeout.Hour1.millis
        lock.lockIfExpired()
        assertTrue(lock.state.value.locked)
    }

    @Test
    fun disabledUnlockNeverAsks() = runTest {
        val auth = FakeDeviceAuth()
        val lock = build(auth, MemorySecureKv(mapOf(LOCK_ENABLED_KEY to "0")))
        lock.load()
        assertEquals(AuthOutcome.Success, lock.unlock())
        assertEquals(0, auth.calls)
        lock.lock()
        assertFalse(lock.state.value.locked)
    }
}

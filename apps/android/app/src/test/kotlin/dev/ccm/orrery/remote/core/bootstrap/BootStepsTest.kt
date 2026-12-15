package dev.ccm.orrery.remote.core.bootstrap

import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class BootStepsTest {
    @Test
    fun allStepsOkReturnsNull() = runTest {
        val ran = mutableListOf<String>()
        val failed = runBootSteps(
            listOf(
                BootStep("a", 1.seconds) { ran += "a" },
                BootStep("b", 1.seconds) { ran += "b" },
            ),
        )
        assertNull(failed)
        assertEquals(listOf("a", "b"), ran)
    }

    @Test
    fun requiredStepOverCapFailsAndStopsTheChain() = runTest {
        val ran = mutableListOf<String>()
        val failed = runBootSteps(
            listOf(
                BootStep("slow", 30.milliseconds) { awaitCancellation() },
                BootStep("after", 1.seconds) { ran += "x" },
            ),
        )
        assertEquals("slow", failed)
        assertTrue(ran.isEmpty())
    }

    @Test
    fun requiredStepThatThrowsFails() = runTest {
        assertEquals("boom", runBootSteps(listOf(BootStep("boom", 1.seconds) { error("x") })))
    }

    @Test
    fun optionalStepOverCapDoesNotFailBoot() = runTest {
        val ran = mutableListOf<String>()
        val failed = runBootSteps(
            listOf(
                BootStep("push", 30.milliseconds, required = false) { awaitCancellation() },
                BootStep("next", 1.seconds) { ran += "n" },
            ),
        )
        assertNull(failed)
        assertEquals(listOf("n"), ran)
    }

    @Test
    fun secondAttemptSucceedsAfterTheFirstTimedOut() = runTest {
        var attempt = 0
        suspend fun launch() = runBootSteps(
            listOf(
                BootStep("host", 30.milliseconds) {
                    attempt++
                    if (attempt == 1) awaitCancellation()
                },
            ),
        )
        assertEquals("host", launch())
        assertNull(launch())
    }

    @Test
    fun openWithRetryGivesUpAfterTries() = runTest {
        var n = 0
        val out = openWithRetry<String>(timeout = 20.milliseconds, gap = 0.milliseconds) {
            n++
            CompletableDeferred<String>().await()
        }
        assertNull(out)
        assertEquals(2, n)
    }

    @Test
    fun openWithRetryReturnsTheFirstSuccess() = runTest {
        var n = 0
        val out = openWithRetry(tries = 3, timeout = 1.seconds, gap = 0.milliseconds) {
            n++
            if (n < 2) error("flaky") else "ok"
        }
        assertEquals("ok", out)
        assertEquals(2, n)
    }

    @Test
    fun routerIsolatesAThrowingSink() {
        val seen = mutableListOf<String>()
        val router = BootErrorRouter(
            sinks = listOf(
                BootErrorSink { _, _, _ -> error("sink") },
                BootErrorSink { _, _, source -> seen += source.name },
            ),
        )
        assertTrue(router.onCoroutine(IllegalStateException("x")))
        assertEquals(listOf("Coroutine"), seen)
    }

    @Test
    fun routerDoesNotReenter() {
        var calls = 0
        lateinit var router: BootErrorRouter
        router = BootErrorRouter(
            sinks = listOf(
                BootErrorSink { e, _, _ ->
                    calls++
                    router.onUncaught(e)
                },
            ),
        )
        router.onUncaught(IllegalStateException())
        assertEquals(1, calls)
    }

    @Test
    fun runnerRetriesAfterAFailedStep() = runTest {
        val scope = TestScope(StandardTestDispatcher(testScheduler))
        var fail = true
        val runner = BootRunner(scope) { listOf(BootStep("migration", 1.seconds) { check(!fail) }) }
        runner.start()
        assertEquals(BootState.Starting, runner.flow.value)
        scope.advanceUntilIdle()
        assertEquals(BootState.Failed("migration"), runner.flow.value)
        fail = false
        runner.retry()
        scope.advanceUntilIdle()
        assertEquals(BootState.Ready, runner.flow.value)
    }
}

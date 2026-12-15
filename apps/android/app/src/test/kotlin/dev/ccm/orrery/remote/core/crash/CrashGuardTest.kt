package dev.ccm.orrery.remote.core.crash

import java.nio.file.Files
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class CrashGuardTest {
    @Test
    fun reportKeepsTypesAndFramesButNoMessages() {
        val error = IllegalStateException("token=abc123", IllegalArgumentException("mkey=zzz"))
        val text = CrashReport.format(error, "main\u0000x", 42, "4.1.1")
        assertTrue(text.contains("at=42"))
        assertTrue(text.contains("version=4.1.1"))
        assertTrue(text.contains("thread=mainx"))
        assertTrue(text.contains("error=java.lang.IllegalStateException"))
        assertTrue(text.contains("cause=java.lang.IllegalArgumentException"))
        assertTrue(text.contains("CrashGuardTest.reportKeepsTypesAndFramesButNoMessages"))
        assertFalse(text.contains("abc123"))
        assertFalse(text.contains("zzz"))
    }

    @Test
    fun reportStopsOnCauseCycles() {
        val a = RuntimeException()
        val b = RuntimeException(a)
        a.initCause(b)
        val text = CrashReport.format(a, "t", 0, "v")
        assertEquals(2, text.lines().count { it.startsWith("error=") || it.startsWith("cause=") })
    }

    @Test
    fun recordWritesTheFileAndCallsTheHook() {
        val dir = Files.createTempDirectory("crash").toFile()
        val seen = mutableListOf<Throwable>()
        val guard = CrashGuard(dir.resolve("crash/last_crash.txt"), "v", { 7 }) { seen += it }
        assertNull(guard.last())
        val error = IllegalStateException("secret")
        guard.record(Thread.currentThread(), error)
        val text = guard.last()!!
        assertTrue(text.contains("error=java.lang.IllegalStateException"))
        assertFalse(text.contains("secret"))
        assertSame(error, seen.single())
        guard.clear()
        assertNull(guard.last())
        dir.deleteRecursively()
    }

    @Test
    fun installChainsToThePreviousHandlerOnce() {
        val before = Thread.getDefaultUncaughtExceptionHandler()
        val dir = Files.createTempDirectory("crash").toFile()
        try {
            val chained = mutableListOf<Throwable>()
            Thread.setDefaultUncaughtExceptionHandler { _, e -> chained += e }
            val guard = CrashGuard(dir.resolve("last.txt"), "v")
            guard.install()
            guard.install()
            val error = RuntimeException()
            Thread.getDefaultUncaughtExceptionHandler()!!.uncaughtException(Thread.currentThread(), error)
            assertEquals(listOf<Throwable>(error), chained)
            assertTrue(dir.resolve("last.txt").isFile)
        } finally {
            Thread.setDefaultUncaughtExceptionHandler(before)
            dir.deleteRecursively()
        }
    }
}

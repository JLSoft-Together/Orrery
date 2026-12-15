package dev.ccm.orrery.remote.feature.viewers.domain

import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class AsyncLoaderTest {
    private fun event(type: String) = JsonObject(mapOf("t" to JsonPrimitive(type)))

    @Test
    fun loadsThenShowsData() = runTest {
        val loader = AsyncLoader(backgroundScope, { "ok" })
        assertTrue(loader.state.value.loading)
        runCurrent()
        val s = loader.state.value
        assertEquals("ok", s.data)
        assertTrue(s.has)
        assertFalse(s.loading)
        assertNull(s.error)
    }

    @Test
    fun failureWithoutDataKeepsErrorAndRetryRecovers() = runTest {
        var fail = true
        val loader = AsyncLoader(backgroundScope, { if (fail) throw ViewerFailure("denied") else "later" })
        runCurrent()
        assertEquals("denied", (loader.state.value.error as ViewerFailure).code)
        assertFalse(loader.state.value.has)
        fail = false
        loader.reload()
        runCurrent()
        assertEquals("later", loader.state.value.data)
        assertNull(loader.state.value.error)
    }

    @Test
    fun slowLoadTimesOutIntoErrorInPlace() = runTest {
        val loader = AsyncLoader(backgroundScope, { delay(60_000); "never" }, timeoutMillis = 5_000)
        advanceTimeBy(4_999)
        assertTrue(loader.state.value.loading)
        advanceTimeBy(2)
        runCurrent()
        val s = loader.state.value
        assertEquals("timeout", (s.error as ViewerFailure).code)
        assertFalse(s.loading)
        assertFalse(s.has)
    }

    @Test
    fun errorAfterDataKeepsOldData() = runTest {
        var fail = false
        val loader = AsyncLoader(backgroundScope, { if (fail) throw ViewerFailure("busy") else "v1" })
        runCurrent()
        fail = true
        loader.reload()
        runCurrent()
        val s = loader.state.value
        assertEquals("v1", s.data)
        assertTrue(s.has)
        assertNotNull(s.error)
    }

    @Test
    fun matchingEventsReloadOnceAfterDebounce() = runTest {
        val bus = MutableSharedFlow<JsonObject>(extraBufferCapacity = 16)
        var loads = 0
        AsyncLoader(backgroundScope, { ++loads }, events = bus, reloadOn = { it["t"] == JsonPrimitive("git.changed") })
        runCurrent()
        assertEquals(1, loads)
        bus.emit(event("git.changed"))
        bus.emit(event("other"))
        bus.emit(event("git.changed"))
        runCurrent()
        advanceTimeBy(300)
        assertEquals(1, loads)
        advanceTimeBy(100)
        runCurrent()
        assertEquals(2, loads)
    }

    @Test
    fun lazyLoaderWaitsForEnsure() = runTest {
        var loads = 0
        val loader = AsyncLoader(backgroundScope, { ++loads }, autoStart = false)
        runCurrent()
        assertEquals(0, loads)
        assertFalse(loader.state.value.loading)
        loader.ensure()
        loader.ensure()
        runCurrent()
        assertEquals(1, loads)
        assertEquals(1, loader.state.value.data)
    }

    @Test
    fun laterReloadWinsOverEarlierSlowOne() = runTest {
        var call = 0
        val loader = AsyncLoader(backgroundScope, {
            val mine = ++call
            if (mine == 1) delay(5_000)
            "r$mine"
        })
        runCurrent()
        loader.reload()
        runCurrent()
        advanceTimeBy(6_000)
        runCurrent()
        assertEquals("r2", loader.state.value.data)
    }
}

package dev.ccm.orrery.remote.remote.cache

import dev.ccm.orrery.remote.remote.store.FIXED_NOW
import dev.ccm.orrery.remote.remote.store.StoreHarness
import dev.ccm.orrery.remote.remote.store.j
import dev.ccm.orrery.remote.remote.store.text
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class MachineCacheTest {
    private fun wsSnapshot(rev: Int) = j("""{"t":"ws.snapshot","rev":$rev,"tabs":[{"key":"a","name":"one","panes":[]}]}""")

    @Test
    fun writtenSnapshotWorkspaceAndPaneTailsAreReadBack() = runTest {
        val blobs = MemoryCacheBlobStore()
        val cache = MachineCache(blobs, UnconfinedTestDispatcher(testScheduler))
        val tail = ByteArray(300) { (it % 256).toByte() }
        val writer = StoreHarness(backgroundScope, cache = cache, tails = { mapOf("pane1" to tail) })
        writer.snapshot(seq = 42)
        writer.s.handleEvent(wsSnapshot(7))
        writer.s.flush()

        val reader = StoreHarness(backgroundScope, cache = cache)
        reader.s.restoreFromCache()
        val view = reader.v
        assertTrue(view.fromCache)
        assertTrue(view.stale)
        assertEquals(42L, view.seq)
        assertEquals(7L, view.wsRev)
        assertEquals(FIXED_NOW, view.updatedAt)
        assertEquals("one", (view.snapshot!!["terminals"] as JsonArray).single().text("title"))
        assertArrayEquals(tail, reader.s.cachedTails["pane1"])

        reader.events(43, "[]")
        assertEquals(listOf("resync"), reader.sentTypes())
        reader.snapshot(seq = 50)
        assertFalse(reader.v.fromCache)
        assertFalse(reader.v.stale)
    }

    @Test
    fun overlappingSavesOfOneMachineAreQueuedAndTheLastOneWins() = runTest {
        val cache = MachineCache(MemoryCacheBlobStore(), UnconfinedTestDispatcher(testScheduler))
        (1..12).map { i -> async { cache.save("m1", CacheEntry(savedAt = FIXED_NOW, seq = i.toLong(), wsRev = 0)) } }.awaitAll()
        assertEquals(12L, cache.load("m1")!!.seq)
    }

    @Test
    fun aCorruptCacheBlobIsIgnored() = runTest {
        val blobs = MemoryCacheBlobStore()
        blobs.write("m1", "{oops")
        blobs.write("m2", """{"savedAt":"x"}""")
        blobs.write("m3", """{"savedAt":1,"seq":"bad"}""")
        val cache = MachineCache(blobs, UnconfinedTestDispatcher(testScheduler))
        assertNull(cache.load("m1"))
        assertNull(cache.load("m2"))
        assertNull(cache.load("m3"))
        val h = StoreHarness(backgroundScope, cache = cache)
        h.s.restoreFromCache()
        assertNull(h.v.snapshot)
    }

    @Test
    fun entryJsonMatchesTheFlutterShape() {
        val entry = CacheEntry(
            savedAt = 1700000000000,
            seq = 3,
            wsRev = 4,
            snapshot = j("""{"terminals":[]}"""),
            tails = mapOf("p" to byteArrayOf(1, 2, 3)),
        )
        val json = entry.toJson()
        assertEquals(listOf("savedAt", "seq", "wsRev", "snapshot", "workspace", "hello", "tails"), json.keys.toList())
        assertEquals(JsonPrimitive("AQID"), (json["tails"] as kotlinx.serialization.json.JsonObject)["p"])
        val back = CacheEntry.fromJson(j("""{"savedAt":1.0,"tails":{"p":"AQID","bad":"!!","n":3}}"""))!!
        assertEquals(1L, back.savedAt)
        assertEquals(0L, back.seq)
        assertEquals(setOf("p"), back.tails.keys)
    }

    @Test
    fun debouncedSaveWritesOnceAfterTheDelay() = runTest {
        val blobs = MemoryCacheBlobStore()
        val cache = MachineCache(blobs, UnconfinedTestDispatcher(testScheduler))
        val h = StoreHarness(backgroundScope, cache = cache)
        h.snapshot(seq = 1)
        h.events(2, "[]")
        runCurrent()
        assertNull(blobs.data["m1"])
        advanceTimeBy(2_001)
        runCurrent()
        assertEquals(2L, cache.load("m1")!!.seq)
    }

    @Test
    fun deleteRemovesTheBlob() = runTest {
        val blobs = MemoryCacheBlobStore()
        val cache = MachineCache(blobs, UnconfinedTestDispatcher(testScheduler))
        cache.save("m1", CacheEntry(savedAt = 1, seq = 1, wsRev = 0))
        cache.delete("m1")
        assertNull(cache.load("m1"))
    }
}

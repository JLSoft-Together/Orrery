package dev.ccm.orrery.remote.core.db

import androidx.room.Room
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class OrreryDbDeviceTest {
    @Test
    fun cacheBlobsUpsertReadDelete() = runBlocking {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val db = Room.inMemoryDatabaseBuilder(context, OrreryDb::class.java).build()
        try {
            var now = 10L
            val blobs = RoomCacheBlobStore({ db.machineCache() }, { now })
            assertNull(blobs.read("m1"))
            blobs.write("m1", "{\"a\":1}")
            now = 20L
            blobs.write("m1", "{\"a\":2}")
            assertEquals("{\"a\":2}", blobs.read("m1"))
            blobs.delete("m1")
            assertNull(blobs.read("m1"))
        } finally {
            db.close()
        }
    }
}

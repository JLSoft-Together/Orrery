package dev.ccm.orrery.remote.feature.drafts

import androidx.room.Room
import org.robolectric.RuntimeEnvironment
import dev.ccm.orrery.remote.core.db.OrreryDb
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.drafts.data.RoomDraftStore
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class RoomDraftStoreTest {
    private lateinit var db: OrreryDb
    private var now = 1_000L
    private val clock = object : AppClock {
        override fun nowMillis(): Long = now
    }

    @Before
    fun open() {
        db = Room.inMemoryDatabaseBuilder(RuntimeEnvironment.getApplication(), OrreryDb::class.java).allowMainThreadQueries().build()
    }

    @After
    fun close() = db.close()

    private fun store() = RoomDraftStore({ db.chatDrafts() }, clock)

    @Test
    fun saveLoadOverwriteAndDeleteByMachineAndPane() = runBlocking {
        val store = store()
        store.save("m", "p", "one")
        store.save("m", "q", "other pane")
        store.save("n", "p", "other machine")
        assertEquals("one", store.load("m", "p"))
        store.save("m", "p", "two")
        assertEquals("two", store.load("m", "p"))
        store.delete("m", "p")
        assertNull(store.load("m", "p"))
        assertEquals("other pane", store.load("m", "q"))
        assertEquals("other machine", store.load("n", "p"))
    }

    @Test
    fun pruneRemovesOnlyOldRows() = runBlocking {
        val store = store()
        now = 100
        store.save("m", "old", "x")
        now = 5_000
        store.save("m", "new", "y")
        store.prune(beforeMillis = 1_000)
        assertNull(store.load("m", "old"))
        assertEquals("y", store.load("m", "new"))
    }

    @Test
    fun versionIsTwoAndTheMigrationCreatesTheTable() {
        assertEquals(2, OrreryDb.VERSION)
        assertEquals(1, OrreryDb.MIGRATIONS.size)
        assertEquals(1, OrreryDb.MIGRATIONS[0].startVersion)
        assertEquals(2, OrreryDb.MIGRATIONS[0].endVersion)
    }
}

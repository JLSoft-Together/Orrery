package dev.ccm.orrery.remote.feature.outbox

import androidx.room.Room
import dev.ccm.orrery.remote.core.db.OrreryDb
import dev.ccm.orrery.remote.feature.outbox.data.RoomOutboxStore
import dev.ccm.orrery.remote.feature.outbox.domain.StoredState
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class OutboxRoomTest {
    private lateinit var db: OrreryDb

    @Before
    fun open() {
        db = Room.inMemoryDatabaseBuilder(RuntimeEnvironment.getApplication(), OrreryDb::class.java).allowMainThreadQueries().build()
    }

    @After
    fun close() = db.close()

    private fun store() = RoomOutboxStore { db.outbox() }

    @Test
    fun addsKeepOrderPerPaneAndMachine() = runBlocking {
        val store = store()
        store.add("m1", "p1", 7, "first", 100)
        store.add("m1", "p2", 0, "other pane", 110)
        store.add("m2", "p1", 0, "other machine", 120)
        store.add("m1", "p1", 7, "second", 130)
        assertEquals(listOf("first", "second"), store.observePane("m1", "p1").first().map { it.text })
        assertEquals(3, store.observeMachine("m1").first().size)
        assertEquals(setOf("m1", "m2"), store.observeMachines().first().toSet())
        assertEquals(2, store.count("m1", "p1"))
        assertEquals(7L, store.observePane("m1", "p1").first().first().marker)
    }

    @Test
    fun stateChangeRemoveAndPrune() = runBlocking {
        val store = store()
        val a = store.add("m", "p", 0, "a", 10)
        val b = store.add("m", "p", 0, "b", 5_000)
        store.setState(a, StoredState.Held)
        assertEquals(StoredState.Held, store.find(a)!!.state)
        store.prune(1_000)
        assertNull(store.find(a))
        store.remove(b)
        assertEquals(0, store.count("m", "p"))
    }
}
